//! The Worker's routes, driven in-process with stand-ins for Cloudflare's services.

use std::{cell::Cell, rc::Rc};

use api::{build_router, enquiry_config};
use futures::executor::block_on;
use http::{Method, Request, StatusCode, header};
use shared::{CONTACT_EMAIL, ENQUIRY_FROM};
use spodeian_site::SiteError;
use spodeian_site::server::{
    ApiMode, LocalFuture, MemoryOutbox, PreviewMailer, RateLimit, Router, Turnstile,
};

struct FixedTurnstile(bool);

impl Turnstile for FixedTurnstile {
    async fn verify(&self, _token: &str, _ip: Option<&str>) -> Result<bool, SiteError> {
        Ok(self.0)
    }
}

struct FixedLimit {
    allow: bool,
    calls: Rc<Cell<u32>>,
}

impl RateLimit for FixedLimit {
    fn allow<'a>(&'a self, _key: &'a str, _per_minute: u32) -> LocalFuture<'a, Option<bool>> {
        self.calls.set(self.calls.get() + 1);
        Box::pin(async move { Some(self.allow) })
    }
}

/// A preview router with every service present.
fn router(human: bool, allow: bool) -> (Router, Rc<Cell<u32>>) {
    let calls = Rc::new(Cell::new(0));
    let router = build_router(
        ApiMode::Preview,
        enquiry_config(None, None),
        Some(PreviewMailer(MemoryOutbox::default())),
        Some(FixedTurnstile(human)),
        Some(MemoryOutbox::default()),
        Some(FixedLimit {
            allow,
            calls: Rc::clone(&calls),
        }),
        Some("admin-secret".into()),
    );
    (router, calls)
}

fn enquiry(origin: &str) -> Request<Vec<u8>> {
    let body = serde_json::json!({
        "name": "Sam Example",
        "email": "sam@example.com",
        "message": "A question about your services.",
        "cf-turnstile-response": "token"
    });
    Request::builder()
        .method(Method::POST)
        .uri("/api/v1/enquiry")
        .header(header::HOST, "preview.example.com")
        .header(header::ORIGIN, origin)
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.to_string().into_bytes())
        .unwrap_or_default()
}

fn outbox(bearer: &str) -> Request<Vec<u8>> {
    Request::builder()
        .uri("/api/v1/_outbox")
        .header(header::AUTHORIZATION, format!("Bearer {bearer}"))
        .body(Vec::new())
        .unwrap_or_default()
}

const ORIGIN: &str = "http://preview.example.com";

#[test]
fn enquiry_is_checked_limited_and_accepted() {
    let (router_ok, calls) = router(true, true);
    let accepted = block_on(router_ok.handle(enquiry(ORIGIN)));
    assert_eq!(accepted.status(), StatusCode::ACCEPTED);
    assert_eq!(calls.get(), 1);

    let foreign = block_on(router_ok.handle(enquiry("https://elsewhere.test")));
    assert_eq!(foreign.status(), StatusCode::FORBIDDEN);
    let robot = block_on(router(false, true).0.handle(enquiry(ORIGIN)));
    assert_eq!(robot.status(), StatusCode::FORBIDDEN);
    let flood = block_on(router(true, false).0.handle(enquiry(ORIGIN)));
    assert_eq!(flood.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[test]
fn outbox_needs_the_admin_token() {
    let (router, _) = router(true, true);
    let refused = block_on(router.handle(outbox("wrong")));
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);
    let allowed = block_on(router.handle(outbox("admin-secret")));
    assert_eq!(allowed.status(), StatusCode::OK);
}

#[test]
fn nothing_is_answered_without_an_api_mode() {
    let router = build_router(
        ApiMode::Off,
        enquiry_config(None, None),
        None::<PreviewMailer<MemoryOutbox>>,
        None::<FixedTurnstile>,
        None::<MemoryOutbox>,
        None::<FixedLimit>,
        None,
    );
    let off = block_on(router.handle(enquiry(ORIGIN)));
    assert_eq!(off.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[test]
fn enquiry_addresses_can_be_overridden() {
    let default = enquiry_config(None, Some("  ".into()));
    assert_eq!(
        (default.from.as_str(), default.to.as_str()),
        (ENQUIRY_FROM, CONTACT_EMAIL)
    );
    let custom = enquiry_config(Some("a@example.com".into()), Some("b@example.com".into()));
    assert_eq!(
        (custom.from.as_str(), custom.to.as_str()),
        ("a@example.com", "b@example.com")
    );
}
