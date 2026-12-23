use salvo::Router;
use salvo::rate_limiter::{BasicQuota, FixedGuard, MokaStore, RemoteIpIssuer};
use salvo::{prelude::*, rate_limiter, size_limiter};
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
async fn output_raw(req: &mut Request) -> String {
    let id = req.param::<String>("id").unwrap_or_default();
    format!("TODO: GET /api/v1/{}", id)
}

#[handler]
async fn create_paste(req: &mut Request, res: &mut Response) -> &'static str {
    let Ok(payload) = req.parse_json::<CreatePaste>().await else {
        res.status_code(StatusCode::BAD_REQUEST);
        return "invalid json format";
    };
    "TODO: POST /api/v1/create"
}
