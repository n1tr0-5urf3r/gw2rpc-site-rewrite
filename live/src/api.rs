//! The HTTP interface.

use crate::limits::Limits;
use crate::maps::Maps;
use crate::store::{Rejection, Secret, Status, Store};
use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Deserializer, de};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How often the list of players is renewed. All visitors in between get the same copy.
pub const REFRESH: Duration = Duration::from_secs(5);
const MAX_BODY: usize = 1024;

#[derive(Default)]
struct Memory {
    store: Store,
    limits: Limits,
    /// The current response for the map page.
    players: Bytes,
}

#[derive(Clone)]
pub struct App {
    maps: Arc<Maps>,
    memory: Arc<Mutex<Memory>>,
}

impl App {
    pub fn new() -> Self {
        let app = Self { maps: Arc::new(Maps::load()), memory: Arc::default() };
        app.refresh(Instant::now());
        app
    }

    pub fn router(&self) -> Router {
        Router::new()
            .route("/api/live/position", post(share))
            // Not DELETE, because firewalls like ModSecurity block that by default.
            .route("/api/live/leave", post(leave))
            .route("/api/live/players", get(players))
            .route("/api/live/health", get(|| async { "ok" }))
            .layer(DefaultBodyLimit::max(MAX_BODY))
            .with_state(self.clone())
    }

    /// Forgets what is outdated and prepares the list of players.
    pub fn refresh(&self, now: Instant) {
        let mut memory = self.memory();
        memory.store.remove_inactive(now);
        memory.limits.forget_outdated(now);
        let snapshot = memory.store.snapshot(now);
        drop(memory);

        let players = serde_json::to_vec(&snapshot).expect("a snapshot is always valid JSON");
        self.memory().players = players.into();
    }

    fn memory(&self) -> MutexGuard<'_, Memory> {
        // The data stays usable even if another request failed while it held the lock.
        self.memory.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Position {
    #[serde(deserialize_with = "secret")]
    id: Secret,
    map: u32,
    x: f64,
    y: f64,
    profession: u8,
    #[serde(default)]
    specialization: u16,
    #[serde(default)]
    mount: u8,
    #[serde(default)]
    commander: bool,
    /// The character's name, if the player wants to be found.
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Leaving {
    #[serde(deserialize_with = "secret")]
    id: Secret,
}

/// Reads 32 hexadecimal digits.
fn secret<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Secret, D::Error> {
    let text = String::deserialize(deserializer)?;
    if text.len() != 32 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(de::Error::custom("id must have 32 hexadecimal digits"));
    }
    u128::from_str_radix(&text, 16).map(u128::to_be_bytes).map_err(de::Error::custom)
}

/// Follows the rules of the game for character names. This also keeps out links and markup, but it
/// cannot tell whether somebody uses the name of another player.
fn is_character_name(name: &str) -> bool {
    (3..=19).contains(&name.chars().count())
        && name.split(' ').all(|word| !word.is_empty() && word.chars().all(char::is_alphabetic))
}

async fn share(
    State(app): State<App>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(position): Json<Position>,
) -> StatusCode {
    let now = Instant::now();
    let mut memory = app.memory();
    let is_joining = !memory.store.contains(&position.id);

    if !memory.limits.allow(client_address(peer, &headers), is_joining, now) {
        return StatusCode::TOO_MANY_REQUESTS;
    }

    let is_valid = app.maps.contains(position.map, position.x, position.y)
        && position.profession <= 20
        && position.mount <= 50
        && position.name.as_deref().is_none_or(is_character_name);

    if !is_valid {
        // Somebody who enters such a map must not stay visible at their last position.
        memory.store.remove(&position.id);
        return StatusCode::UNPROCESSABLE_ENTITY;
    }

    let status = Status {
        map: position.map,
        x: position.x,
        y: position.y,
        profession: position.profession,
        specialization: position.specialization,
        mount: position.mount,
        commander: position.commander,
    };

    let Ok(public_id) = getrandom::u32() else { return StatusCode::INTERNAL_SERVER_ERROR };

    match memory.store.update(position.id, status, position.name, public_id, now) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(Rejection::TooSoon) => StatusCode::TOO_MANY_REQUESTS,
        Err(Rejection::Full) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

/// Always possible, even above the rate limit, and takes effect at once.
async fn leave(State(app): State<App>, Json(leaving): Json<Leaving>) -> StatusCode {
    let was_sharing = app.memory().store.remove(&leaving.id);
    if was_sharing {
        app.refresh(Instant::now());
    }
    StatusCode::NO_CONTENT
}

async fn players(State(app): State<App>) -> Response {
    let headers = [
        (header::CONTENT_TYPE, HeaderValue::from_static("application/json")),
        (header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=5")),
    ];
    (headers, app.memory().players.clone()).into_response()
}

/// Apache passes the visitor's address on as the last entry of `X-Forwarded-For`. The entries
/// before it come from the visitor and could be made up.
fn client_address(peer: SocketAddr, headers: &HeaderMap) -> IpAddr {
    headers
        .get_all("x-forwarded-for")
        .iter()
        .next_back()
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.rsplit(',').next())
        .and_then(|address| address.trim().parse().ok())
        .unwrap_or(peer.ip())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    const ID: &str = "00112233445566778899aabbccddeeff";

    fn position() -> Value {
        json!({ "id": ID, "map": 15, "x": 44000.0, "y": 29000.0, "profession": 1, "specialization": 27, "mount": 5, "commander": true })
    }

    async fn send(app: &App, action: &str, body: String, address: &str) -> StatusCode {
        let request = Request::builder()
            .method("POST")
            .uri(format!("/api/live/{action}"))
            .header("content-type", "application/json")
            .header("x-forwarded-for", address)
            .extension(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 1))))
            .body(Body::from(body))
            .unwrap();
        app.router().oneshot(request).await.unwrap().status()
    }

    async fn visible(app: &App) -> Value {
        app.refresh(Instant::now() + Duration::from_secs(61));
        let request = Request::get("/api/live/players").body(Body::empty()).unwrap();
        let response = app.router().oneshot(request).await.unwrap();
        serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes()).unwrap()
    }

    #[tokio::test]
    async fn shares_a_position_without_revealing_the_secret() {
        let app = App::new();
        assert_eq!(send(&app, "position", position().to_string(), "192.0.2.1").await, StatusCode::NO_CONTENT);

        let players = visible(&app).await;
        let player = &players["players"][0];
        assert_eq!(
            (&player["m"], &player["s"], &player["r"], &player["c"]),
            (&json!(15), &json!(27), &json!(5), &json!(1))
        );
        assert_eq!(players["maps"]["15"], 1);
        assert_eq!(player.get("n"), None);
        assert!(!players.to_string().contains(ID));
        assert!(!players.to_string().contains("192.0.2.1"));
    }

    #[tokio::test]
    async fn shows_the_name_if_the_player_wants_that() {
        for name in ["Nèevo", "Berthilde S M", "Logan Thackeray"] {
            let app = App::new();
            let mut body = position();
            body["name"] = json!(name);
            assert_eq!(send(&app, "position", body.to_string(), "192.0.2.1").await, StatusCode::NO_CONTENT);
            assert_eq!(visible(&app).await["players"][0]["n"], name);
        }
    }

    #[tokio::test]
    async fn leaving_takes_effect_at_once() {
        let app = App::new();
        send(&app, "position", position().to_string(), "192.0.2.1").await;
        assert_eq!(send(&app, "leave", json!({ "id": ID }).to_string(), "192.0.2.1").await, StatusCode::NO_CONTENT);
        assert_eq!(visible(&app).await["players"], json!([]));
    }

    #[tokio::test]
    async fn entering_a_forbidden_map_hides_the_player() {
        let app = App::new();
        send(&app, "position", position().to_string(), "192.0.2.1").await;

        let mut in_wvw = position();
        in_wvw["map"] = json!(38);
        assert_eq!(send(&app, "position", in_wvw.to_string(), "192.0.2.1").await, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(visible(&app).await["players"], json!([]));
    }

    #[tokio::test]
    async fn rejects_invalid_requests() {
        let app = App::new();
        let mut cases = vec![String::new(), "{".into(), "[]".into(), "x".repeat(5000)];
        for (field, value) in [
            ("id", json!("short")),
            ("id", json!("+0112233445566778899aabbccddeeff")),
            ("map", json!(-1)),
            ("map", json!("15")),
            ("x", json!(1e300)),
            ("x", json!(null)),
            ("profession", json!(200)),
            ("account", json!("Logan.1234")),
            ("name", json!("")),
            ("name", json!("Lo")),
            ("name", json!("<b>Logan</b>")),
            ("name", json!("gw2 com")),
            ("name", json!("Logan  Thackeray")),
            ("name", json!("Logan Thackeray the Third")),
            ("name", json!("Logan\u{202e}")),
        ] {
            let mut body = position();
            body[field] = value;
            cases.push(body.to_string());
        }

        for (index, body) in cases.into_iter().enumerate() {
            let status = send(&app, "position", body.clone(), &format!("192.0.2.{index}")).await;
            assert!(status.is_client_error(), "{status} for {:.80}", body);
        }
        assert_eq!(visible(&app).await["players"], json!([]));
    }

    #[tokio::test]
    async fn one_address_cannot_add_many_players() {
        let app = App::new();
        for index in 0..100 {
            let mut body = position();
            body["id"] = json!(format!("{index:032x}"));
            // The first entry is made up by the sender and must not help.
            send(&app, "position", body.to_string(), &format!("10.0.0.{index}, 192.0.2.1")).await;
        }
        assert_eq!(visible(&app).await["players"].as_array().unwrap().len(), 6);
    }
}
