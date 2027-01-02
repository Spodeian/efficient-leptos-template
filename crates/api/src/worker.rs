//! Cloudflare Workers fetch entrypoint delegating `/api/*` to the `axum` router.
// no-cover-file: wasm32 Cloudflare Worker fetch entrypoint; all routing logic lives in crate::build_router (covered by tests/integration.rs)

use tower_service::Service;
use worker::{Context, Env, HttpRequest, event};

#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    _env: Env,
    _ctx: Context,
) -> worker::Result<axum::http::Response<axum::body::Body>> {
    let mut router = crate::build_router();
    Ok(router.call(req).await.unwrap_or_else(|e| match e {}))
}
