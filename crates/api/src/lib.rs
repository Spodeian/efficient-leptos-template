//! The Worker API, built on `spodeian_site::server`.
#![warn(missing_docs)]

use std::rc::Rc;

use shared::{CONTACT_EMAIL, ENQUIRY_FROM, SITE};
use spodeian_site::server::{
    ApiMode, EnquiryConfig, Mailer, Outbox, RateLimit, Router, Turnstile, enquiry, has_bearer,
    outbox,
};

mod accounts;
#[cfg(target_arch = "wasm32")]
mod worker;

/// Builds [`EnquiryConfig`] from optional `ENQUIRY_FROM` / `ENQUIRY_TO` overrides.
#[must_use]
pub fn enquiry_config(from: Option<String>, to: Option<String>) -> EnquiryConfig {
    let non_empty = |v: Option<String>, fallback: &str| {
        v.map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| fallback.to_string())
    };
    EnquiryConfig {
        brand: SITE.brand.name.to_string(),
        from: non_empty(from, ENQUIRY_FROM),
        to: non_empty(to, CONTACT_EMAIL),
    }
}

/// Builds the [`Router`] from `SITE.api` with the caller's effect implementations.
#[must_use]
pub fn build_router<M, T, O, L>(
    mode: ApiMode,
    config: EnquiryConfig,
    mailer: Option<M>,
    turnstile: Option<T>,
    outbox_store: Option<O>,
    limiter: Option<L>,
    admin_token: Option<String>,
) -> Router
where
    M: Mailer + 'static,
    T: Turnstile + 'static,
    O: Outbox + 'static,
    L: RateLimit + 'static,
{
    let config = Rc::new(config);
    let mailer = mailer.map(Rc::new);
    let turnstile = turnstile.map(Rc::new);
    let outbox_store = outbox_store.map(Rc::new);

    let mut router = Router::new(&SITE, mode)
        .on("enquiry", {
            let config = Rc::clone(&config);
            let mailer = mailer.clone();
            let turnstile = turnstile.clone();
            move |req| {
                let config = Rc::clone(&config);
                let mailer = mailer.clone();
                let turnstile = turnstile.clone();
                async move { enquiry(req, &config, mailer.as_deref(), turnstile.as_deref()).await }
            }
        })
        .on("outbox", {
            let outbox_store = outbox_store.clone();
            move |_| {
                let outbox_store = outbox_store.clone();
                async move { outbox(outbox_store.as_deref()).await }
            }
        });

    if let Some(limiter) = limiter {
        router = router.rate_limit(limiter);
    }
    if let Some(token) = admin_token.filter(|t| !t.is_empty()) {
        router = router.admin(move |req| has_bearer(req, &token));
    }
    router
}
