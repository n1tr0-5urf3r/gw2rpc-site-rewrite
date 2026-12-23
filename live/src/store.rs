//! Keeps positions in memory and decides what others can see of them.

use serde::Serialize;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::{Duration, Instant};

/// How late positions are shown, so that nobody can be followed in real time.
pub const DELAY: Duration = Duration::from_secs(30);
/// How long a player stays without sending anything.
pub const TIMEOUT: Duration = Duration::from_secs(90);
/// Clients send every 10 seconds. Some tolerance allows for unsteady connections.
pub const MIN_INTERVAL: Duration = Duration::from_secs(8);
/// Positions are rounded to this many continent units, about 30 metres.
const GRID: f64 = 48.0;
const MAX_PLAYERS: usize = 20_000;

/// The secret with which a client identifies itself. It is never shown to others.
pub type Secret = [u8; 16];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Status {
    pub map: u32,
    pub x: f64,
    pub y: f64,
    pub profession: u8,
    pub specialization: u16,
    pub mount: u8,
    pub commander: bool,
}

struct Player {
    /// Only set if the player chose to show it. Not part of the history, so that it is always the
    /// latest choice that counts.
    name: Option<String>,
    /// Lets the map page follow a marker between two updates. Random, and new for each session.
    public_id: u32,
    last_seen: Instant,
    /// Oldest first. Holds little more than the last `DELAY`.
    history: VecDeque<(Instant, Status)>,
}

#[derive(Debug, PartialEq)]
pub enum Rejection {
    TooSoon,
    Full,
}

#[derive(Default)]
pub struct Store {
    players: HashMap<Secret, Player>,
}

/// One player as the map page sees them. Short names keep the response small.
#[derive(Debug, PartialEq, Serialize)]
pub struct Marker {
    id: u32,
    m: u32,
    x: i64,
    y: i64,
    p: u8,
    s: u16,
    r: u8,
    c: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    n: Option<String>,
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Snapshot {
    pub delay: u64,
    pub players: Vec<Marker>,
    /// Number of players by map.
    pub maps: BTreeMap<u32, usize>,
}

impl Store {
    pub fn contains(&self, secret: &Secret) -> bool {
        self.players.contains_key(secret)
    }

    pub fn update(
        &mut self,
        secret: Secret,
        status: Status,
        name: Option<String>,
        public_id: u32,
        now: Instant,
    ) -> Result<(), Rejection> {
        if let Some(player) = self.players.get_mut(&secret) {
            if now.duration_since(player.last_seen) < MIN_INTERVAL {
                return Err(Rejection::TooSoon);
            }
            player.last_seen = now;
            player.name = name;
            player.history.push_back((now, status));
            player.forget_outdated(now);
            return Ok(());
        }

        if self.players.len() >= MAX_PLAYERS {
            return Err(Rejection::Full);
        }

        self.players
            .insert(secret, Player { name, public_id, last_seen: now, history: VecDeque::from([(now, status)]) });
        Ok(())
    }

    /// Forgets a player at once, including positions that were not shown yet. Returns whether
    /// there was such a player.
    pub fn remove(&mut self, secret: &Secret) -> bool {
        self.players.remove(secret).is_some()
    }

    pub fn remove_inactive(&mut self, now: Instant) {
        self.players.retain(|_, player| now.duration_since(player.last_seen) < TIMEOUT);
    }

    pub fn snapshot(&self, now: Instant) -> Snapshot {
        let mut snapshot = Snapshot { delay: DELAY.as_secs(), ..Snapshot::default() };

        for player in self.players.values() {
            if now.duration_since(player.last_seen) >= TIMEOUT {
                continue;
            }
            if let Some(status) = player.visible(now) {
                *snapshot.maps.entry(status.map).or_default() += 1;
                snapshot.players.push(Marker {
                    id: player.public_id,
                    m: status.map,
                    x: round(status.x),
                    y: round(status.y),
                    p: status.profession,
                    s: status.specialization,
                    r: status.mount,
                    c: status.commander.into(),
                    n: player.name.clone(),
                });
            }
        }

        // The order must not reveal anything, such as who joined when.
        snapshot.players.sort_unstable_by_key(|marker| marker.id);
        snapshot
    }
}

impl Player {
    /// The latest status that is old enough to be shown.
    fn visible(&self, now: Instant) -> Option<&Status> {
        self.history.iter().rev().find(|(time, _)| now.duration_since(*time) >= DELAY).map(|(_, status)| status)
    }

    /// Keeps only what is still to be shown.
    fn forget_outdated(&mut self, now: Instant) {
        while self.history.get(1).is_some_and(|(time, _)| now.duration_since(*time) >= DELAY) {
            self.history.pop_front();
        }
    }
}

fn round(value: f64) -> i64 {
    ((value / GRID).round() * GRID) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALICE: Secret = [1; 16];
    const BOB: Secret = [2; 16];

    fn at(x: f64) -> Status {
        Status { map: 15, x, y: 29000.0, profession: 1, specialization: 27, mount: 5, commander: false }
    }

    fn seconds(count: u64) -> Duration {
        Duration::from_secs(count)
    }

    #[test]
    fn shows_positions_only_after_the_delay() {
        let (mut store, start) = (Store::default(), Instant::now());

        let walk = |steps: std::ops::RangeInclusive<u64>, store: &mut Store| {
            for step in steps {
                store.update(ALICE, at(43000.0 + 480.0 * step as f64), None, 7, start + seconds(10 * step)).unwrap();
            }
        };

        walk(0..=2, &mut store);
        assert!(store.snapshot(start + seconds(29)).players.is_empty());
        assert_eq!(store.snapshot(start + seconds(30)).players[0].x, round(43000.0));

        walk(3..=4, &mut store);
        assert_eq!(store.snapshot(start + seconds(45)).players[0].x, round(43480.0));
        assert_eq!(store.snapshot(start + seconds(45)).maps[&15], 1);
    }

    #[test]
    fn shows_a_name_only_as_long_as_the_player_wants() {
        let (mut store, start) = (Store::default(), Instant::now());
        let name = || Some("Logan Thackeray".to_owned());

        store.update(ALICE, at(43000.0), name(), 7, start).unwrap();
        assert_eq!(store.snapshot(start + DELAY).players[0].n, name());

        store.update(ALICE, at(43000.0), None, 7, start + DELAY).unwrap();
        assert_eq!(store.snapshot(start + DELAY).players[0].n, None);
    }

    #[test]
    fn rounds_positions() {
        let (mut store, start) = (Store::default(), Instant::now());
        store.update(ALICE, at(43001.23), None, 7, start).unwrap();

        let marker = &store.snapshot(start + DELAY).players[0];
        assert_eq!((marker.x % 48, marker.y % 48), (0, 0));
        assert!((marker.x - 43001).abs() <= 24);
    }

    #[test]
    fn leaving_removes_everything_at_once() {
        let (mut store, start) = (Store::default(), Instant::now());
        store.update(ALICE, at(43000.0), None, 7, start).unwrap();
        store.update(BOB, at(44000.0), None, 8, start).unwrap();
        store.remove(&ALICE);

        let snapshot = store.snapshot(start + DELAY);
        assert_eq!(snapshot.players.iter().map(|marker| marker.id).collect::<Vec<_>>(), [8]);
        assert!(!store.contains(&ALICE));
    }

    #[test]
    fn forgets_inactive_players() {
        let (mut store, start) = (Store::default(), Instant::now());
        store.update(ALICE, at(43000.0), None, 7, start).unwrap();

        assert_eq!(store.snapshot(start + TIMEOUT - seconds(1)).players.len(), 1);
        assert!(store.snapshot(start + TIMEOUT).players.is_empty());
        store.remove_inactive(start + TIMEOUT);
        assert!(!store.contains(&ALICE));
    }

    #[test]
    fn keeps_no_history_beyond_the_delay() {
        let (mut store, start) = (Store::default(), Instant::now());
        for step in 0..500 {
            store.update(ALICE, at(43000.0), None, 7, start + seconds(10 * step)).unwrap();
        }
        assert!(store.players[&ALICE].history.len() <= 5);
    }

    #[test]
    fn rejects_updates_that_come_too_soon() {
        let (mut store, start) = (Store::default(), Instant::now());
        store.update(ALICE, at(43000.0), None, 7, start).unwrap();

        assert_eq!(store.update(ALICE, at(43000.0), None, 7, start + seconds(3)), Err(Rejection::TooSoon));
        assert_eq!(store.update(ALICE, at(43000.0), None, 7, start + seconds(10)), Ok(()));
    }

    #[test]
    fn limits_the_number_of_players() {
        let (mut store, start) = (Store::default(), Instant::now());
        for index in 0..MAX_PLAYERS as u128 {
            store.update(index.to_be_bytes(), at(43000.0), None, index as u32, start).unwrap();
        }
        assert_eq!(store.update([0xff; 16], at(43000.0), None, 1, start), Err(Rejection::Full));
    }
}
