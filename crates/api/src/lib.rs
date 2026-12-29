//! Optional Cloudflare Worker JSON API built with `axum`.
#![warn(missing_docs)]

use axum::{Json, Router, routing::get};
use shared::HealthResponse;

#[cfg(target_arch = "wasm32")]
mod worker;

/// Builds the standalone `axum` router served under `/api/*`.
pub fn build_router() -> Router {
    Router::new().route("/api/health", get(health))
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
    })
}
