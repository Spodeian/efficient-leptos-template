//! Cloudflare Workers entry point wiring `spodeian_site::server` into the site.
// no-cover-file: only runs inside a Worker; the routing it wires is tested in tests/

use spodeian_site::server::{
    ApiMode, ByMode, CloudflareMailer, CloudflareRateLimit, CloudflareTurnstile, KvOutbox,
    PreviewMailer, mode, serve,
};
use worker::{Context, Env, HttpRequest, HttpResponse, event};

use crate::{build_router, enquiry_config};

#[event(fetch, respond_with_errors)]
async fn fetch(request: HttpRequest, env: Env, _ctx: Context) -> worker::Result<HttpResponse> {
    let mode = mode(&env);
    let config = enquiry_config(
        env.var("ENQUIRY_FROM").ok().map(|v| v.to_string()),
        env.var("ENQUIRY_TO").ok().map(|v| v.to_string()),
    );
    let mailer = ByMode::pick(
        mode,
        || env.send_email("EMAIL").ok().map(CloudflareMailer),
        || env.kv("OUTBOX").ok().map(|kv| PreviewMailer(KvOutbox(kv))),
    );
    let turnstile = ByMode::pick(
        mode,
        || CloudflareTurnstile::live(&env),
        || Some(CloudflareTurnstile::preview()),
    );
    let outbox = (mode == ApiMode::Preview)
        .then(|| env.kv("OUTBOX").ok().map(KvOutbox))
        .flatten();
    let admin_token = env
        .secret("OUTBOX_TOKEN")
        .ok()
        .map(|s| s.to_string())
        .filter(|s| !s.is_empty());

    let router = build_router(
        mode,
        config,
        mailer,
        turnstile,
        outbox,
        Some(CloudflareRateLimit(env.clone())),
        admin_token,
    );
    let router = crate::accounts::mount(router, &env, mode)?;
    serve(&router, request).await
}
