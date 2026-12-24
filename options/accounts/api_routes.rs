//! What the Worker serves.

use spodeian_site::manifest::{ApiRoute, Auth, Effect, Limit, Method, Trust};

/// Sender of enquiry mail unless `ENQUIRY_FROM` says otherwise.
pub const ENQUIRY_FROM: &str = "website@{{domain}}";

/// Worker routes. The Worker answers nothing unless `API_MODE` is `preview` or `live`.
pub const API_ROUTES: &[ApiRoute] = &[
    ApiRoute {
        id: "enquiry",
        method: Method::Post,
        path: "/api/v1/enquiry",
        why: &[Trust::Secret, Trust::Authority],
        auth: Auth::Public,
        effects: &[Effect::Email],
        limit: Limit::per_minute(10),
    },
    ApiRoute {
        id: "outbox",
        method: Method::Get,
        path: "/api/v1/_outbox",
        why: &[Trust::Private],
        auth: Auth::Admin,
        effects: &[],
        limit: Limit::per_minute(10),
    },
    // Accounts (spodeian_site::server::Passkeys, Profiles and Moderation).
    public("passkey-register-start", "/api/v1/passkey/register/start"),
    public("passkey-register-finish", "/api/v1/passkey/register/finish"),
    public("passkey-sign-in-start", "/api/v1/passkey/sign-in/start"),
    public("passkey-sign-in-finish", "/api/v1/passkey/sign-in/finish"),
    public("email-link-start", "/api/v1/email/start"),
    public("email-link-finish", "/api/v1/email/finish"),
    member("me", Method::Get, "/api/v1/me"),
    member("sign-out", Method::Post, "/api/v1/me/sign-out"),
    member("sessions", Method::Get, "/api/v1/me/sessions"),
    member("end-session", Method::Post, "/api/v1/me/sessions/end"),
    member("export", Method::Get, "/api/v1/me/export"),
    member("delete-account", Method::Post, "/api/v1/me/delete"),
    member("profile-edit", Method::Post, "/api/v1/me/profile"),
    member("report", Method::Post, "/api/v1/report"),
    member("block", Method::Post, "/api/v1/block"),
    member("unblock", Method::Post, "/api/v1/unblock"),
    member("mute", Method::Post, "/api/v1/mute"),
    member("unmute", Method::Post, "/api/v1/unmute"),
    member("relations", Method::Get, "/api/v1/me/relations"),
    staff("moderation-queue", Method::Get, "/api/v1/admin/reports"),
    staff("moderation-resolve", Method::Post, "/api/v1/admin/resolve"),
    staff(
        "profiles-republish",
        Method::Post,
        "/api/v1/admin/republish",
    ),
];

/// Signing in: anyone may try, and the Worker is the authority.
const fn public(id: &'static str, path: &'static str) -> ApiRoute {
    ApiRoute {
        id,
        method: Method::Post,
        path,
        why: &[Trust::Authority],
        auth: Auth::Public,
        effects: &[],
        limit: Limit::per_minute(10),
    }
}

/// A member's own data. `me` is asked on every page, hence the higher limit.
const fn member(id: &'static str, method: Method, path: &'static str) -> ApiRoute {
    ApiRoute {
        id,
        method,
        path,
        why: &[Trust::Private],
        auth: Auth::Session,
        effects: &[],
        limit: Limit::per_minute(60),
    }
}

/// Moderation, for staff.
const fn staff(id: &'static str, method: Method, path: &'static str) -> ApiRoute {
    ApiRoute {
        id,
        method,
        path,
        why: &[Trust::Private],
        auth: Auth::Admin,
        effects: &[],
        limit: Limit::per_minute(10),
    }
}
