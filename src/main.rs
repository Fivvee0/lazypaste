// Endpoints:
// POST /api/v1/create [max_size: 256KB, limit: 10/min, max_ttl: 7d]
// GET /api/v1/{id} [output_raw]
// GET /q/{id} [output_pretty]
// GET / [create_paste_pretty]

mod db;
mod model;
mod route;

use tracing::*;
use tracing_subscriber::fmt;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    fmt::init();

    info!("Hello");

    Ok(())
}
