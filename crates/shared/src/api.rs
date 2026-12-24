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
];
