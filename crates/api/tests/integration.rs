//! In-process tests for the standalone `axum` API router.

use api::build_router;
use futures::executor::block_on;
use http::{Request, StatusCode};
use tower::ServiceExt;

#[test]
fn health_endpoint_returns_ok() {
    let app = build_router();
    let req = Request::builder()
        .uri("/api/health")
        .body(axum::body::Body::empty())
        .unwrap();
    let resp = block_on(app.oneshot(req)).unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}
