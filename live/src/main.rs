//! Receives the positions of players who share them, and hands them to the live map on
//! gw2rpc.info. Everything is kept in memory only and nothing about players is logged.

mod api;
mod limits;
mod maps;
mod store;

use api::App;
use std::net::SocketAddr;
use std::time::Instant;
use tokio::signal::unix::{SignalKind, signal};

const DEFAULT_ADDRESS: &str = "127.0.0.1:8090";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address: SocketAddr = std::env::var("LISTEN").unwrap_or_else(|_| DEFAULT_ADDRESS.into()).parse()?;
    let app = App::new();

    tokio::spawn({
        let app = app.clone();
        async move {
            let mut interval = tokio::time::interval(api::REFRESH);
            loop {
                interval.tick().await;
                app.refresh(Instant::now());
            }
        }
    });

    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Listening on {address}");

    axum::serve(listener, app.router().into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

/// Docker stops a container with SIGTERM, a terminal with SIGINT.
async fn shutdown() {
    let mut terminate = signal(SignalKind::terminate()).expect("signals are always available on Linux");
    tokio::select! {
        _ = terminate.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
}
