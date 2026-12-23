mod db;
mod model;
mod route;

use anyhow::Context;
use rust_embed::RustEmbed;
use salvo::conn::TcpListener;
use salvo::conn::rustls::{Keycert, RustlsConfig};
use salvo::prelude::*;
use std::env;
use std::time::Duration;
use tracing::*;
use tracing_subscriber::fmt;

const MAX_SIZE: u64 = 256 * 1024; // 256KB
const RATELIMIT: usize = 10; // 10reg/min
const SERVER_BIND: &str = "0.0.0.0:8443";
const DB_PATH: &str = "lazypaste.redb";
const PASTE_ID_LEN: usize = 8;

const DEFAULT_TTL_SECS: u64 = 24 * 60 * 60; // 1d
const MAX_TTL_SECS: u64 = 7 * 24 * 60 * 60; // 7d

const CACHE_SIZE: usize = 4 * 1024 * 1024 * 1024; // 4gb cache

const REAP_DELAY: u64 = 60; // 60s

#[derive(RustEmbed)]
#[folder = "static"]
struct Assets;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    fmt::init();

    let tls_cert_path = env::var("TLS_CERT").unwrap_or("tls/cert.pem".into());
    let tls_key_path = env::var("TLS_KEY").unwrap_or("tls/key.pem".into());

    let tls_config = RustlsConfig::new(
        Keycert::new()
            .cert_from_path(tls_cert_path)
            .context("can't find tls/cert.pem")?
            .key_from_path(tls_key_path)
            .context("can't find tls/key.pem")?,
    );

    let db = db::init_db(DB_PATH.into())?;

    let reap_db = db.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(REAP_DELAY));
        loop {
            interval.tick().await;
            let db_clone = reap_db.clone();
            if let Err(e) = tokio::task::spawn_blocking(move || db::reap(&db_clone)).await {
                error!("Reap task panicked: {e}");
            }
        }
    });

    let tcp_listener = TcpListener::new(SERVER_BIND).rustls(tls_config.clone());
    let quinn_listener = QuinnListener::new(tls_config.clone().build_quinn_config()?, SERVER_BIND);
    let acceptor = tcp_listener.join(quinn_listener).bind().await;
    Server::new(acceptor)
        .serve(route::router().hoop(affix_state::inject(db.clone())))
        .await;

    Ok(())
}
