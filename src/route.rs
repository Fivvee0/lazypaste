use crate::db;
use crate::model::{CreatePasteResponse, Paste};
use redb::Database;
use salvo::Router;
use salvo::rate_limiter::{BasicQuota, FixedGuard, MokaStore, RemoteIpIssuer};
use salvo::{prelude::*, rate_limiter, size_limiter};
use std::sync::Arc;
use tracing::*;

use crate::model::CreatePaste;

// Endpoints:
// POST /api/v1/create [create_paste], [max_size, ratelimit, max_ttl]
// GET /api/v1/{id} [output_raw]
// GET /q/{id} [output_pretty]
// GET / [create_paste_pretty]

pub fn router() -> Router {
    Router::new()
        .get(create_paste_pretty)
        .push(
            Router::with_path("api/v1")
                .push(
                    Router::with_path("create")
                        .hoop(size_limiter::max_size(crate::MAX_SIZE))
                        .hoop(rate_limiter::RateLimiter::new(
                            FixedGuard::new(),
                            MokaStore::new(),
                            RemoteIpIssuer,
                            BasicQuota::per_minute(crate::RATELIMIT),
                        ))
                        .post(create_paste),
                )
                .push(
                    Router::with_path("{id}")
                        .hoop(rate_limiter::RateLimiter::new(
                            FixedGuard::new(),
                            MokaStore::new(),
                            RemoteIpIssuer,
                            BasicQuota::per_minute(crate::RATELIMIT),
                        ))
                        .get(output_raw),
                ),
        )
        .push(Router::with_path("q/{id}").get(output_pretty))
}

#[handler]
async fn create_paste_pretty() -> &'static str {
    "TODO: GET / "
}

#[handler]
async fn output_pretty(req: &mut Request) -> String {
    let id = req.param::<String>("id").unwrap_or_default();
    format!("TODO: GET /q/{}", id)
}

#[handler]
async fn output_raw(
    req: &mut Request,
    depot: &mut Depot,
    res: &mut Response,
) -> anyhow::Result<()> {
    if let Some(id) = req.param::<String>("id") {
        let db = depot
            .get_typed::<Arc<Database>>()
            .map_err(|_| anyhow::anyhow!("Database missing in Depot"))?
            .clone();
        if let Some(output) = tokio::task::spawn_blocking(move || db::read(&db, &id)).await?? {
            res.headers_mut().insert(
                salvo::http::header::CONTENT_TYPE,
                salvo::http::HeaderValue::from_static("text/plain; charset=utf-8"),
            );
            res.render(output.content);
        } else {
            res.status_code(StatusCode::NOT_FOUND);
            res.render("Paste not found or expired");
        }
    } else {
        res.status_code(StatusCode::BAD_REQUEST);
        res.render("Id param not found");
    }

    Ok(())
}

#[handler]
async fn create_paste(
    req: &mut Request,
    depot: &mut Depot,
    res: &mut Response,
) -> anyhow::Result<()> {
    let Ok(payload) = req.parse_json::<CreatePaste>().await else {
        res.status_code(StatusCode::BAD_REQUEST);
        res.render("Invalid JSON format");
        return Ok(());
    };

    if payload.content.is_empty() {
        res.status_code(StatusCode::BAD_REQUEST);
        res.render("Content cannot be empty");
        return Ok(());
    }

    if let Some(0) = payload.max_reads {
        res.status_code(StatusCode::BAD_REQUEST);
        res.render("max_reads must be at least 1");
        return Ok(());
    }

    let ttl = payload
        .expires_after
        .unwrap_or(crate::DEFAULT_TTL_SECS)
        .clamp(1, crate::MAX_TTL_SECS);

    let paste = Paste {
        content: payload.content,
        expires: db::now_unix() + ttl,
        remaining_reads: payload.max_reads.min(Some(u32::MAX)),
    };

    let db = depot
        .get_typed::<Arc<Database>>()
        .map_err(|_| anyhow::anyhow!("Database missing in Depot"))?
        .clone();

    let id = nanoid::nanoid!(crate::PASTE_ID_LEN);
    let id_clone = id.clone();

    tokio::task::spawn_blocking(move || db::save(&db, &id_clone, &paste)).await??;

    res.status_code(StatusCode::CREATED);
    res.render(Json(CreatePasteResponse {
        url_pretty: format!("/q/{id}"),
        url_raw: format!("/api/v1/{id}"),
        id,
    }));

    Ok(())
}
