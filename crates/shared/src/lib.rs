//! Everything the site is: its pages, navigation, API routes and guard rules.
#![warn(missing_docs)]

use spodeian_site::manifest::{
    ApiRoute, Auth, Brand, Effect, GuardRules, Limit, Link, LinkGroup, Method, Nav, PageDef,
    SiteKind, SiteManifest, Trust, page,
};
use spodeian_tokens::ThemeMode;

/// Where visitors write, and where enquiries go unless `ENQUIRY_TO` says otherwise.
pub const CONTACT_EMAIL: &str = "hello@{{domain}}";

/// Sender of enquiry mail unless `ENQUIRY_FROM` says otherwise.
pub const ENQUIRY_FROM: &str = "website@{{domain}}";

/// The site's pages, in the order they are built.
pub const PAGES: &[PageDef] = &[
    page(
        "home",
        "/",
        "{{brand_name}}",
        "What {{brand_name}} offers, who it is for and how to get started.",
    )
    .label("Home")
    .sitemap("1.0"),
    page(
        "about",
        "/about",
        "About",
        "About {{brand_name}}: who we are, how we work and why to trust us.",
    )
    .nav(Nav::Primary)
    .sitemap("0.8"),
    page(
        "contact",
        "/contact",
        "Contact",
        "Get in touch with {{brand_name}} by email with a question or a booking.",
    )
    .nav(Nav::Primary)
    .sitemap("0.8"),
    page(
        "privacy",
        "/privacy",
        "Privacy",
        "How {{brand_name}} collects, uses and looks after your information.",
    )
    .nav(Nav::FooterOnly)
    .sitemap("0.3"),
    page(
        "not-found",
        "/404",
        "Page not found",
        "There is no page at this address. Return home or get in touch.",
    ),
];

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

/// The manifest that drives routes, navigation, metadata and guard rules.
pub const SITE: SiteManifest = SiteManifest {
    id: "{{project-name}}",
    brand: Brand {
        name: "{{brand_name}}",
        accent: "#1B365D",
        time_zone: "Australia/Melbourne",
        ..Brand::EMPTY
    },
    base_url: "https://{{domain}}",
    pages: PAGES,
    api: API_ROUTES,
    footer: &[LinkGroup {
        title: "{{brand_name}}",
        links: &[
            Link {
                label: "About",
                href: "/about",
            },
            Link {
                label: "Contact",
                href: "/contact",
            },
            Link {
                label: "Privacy",
                href: "/privacy",
            },
        ],
    }],
    guard: GuardRules {
        // Terms that must never appear on the site.
        forbidden: &["{{forbidden_term}}"],
        ..GuardRules::NONE
    },
    kind: SiteKind::Brochure,
    default_theme: ThemeMode::Light,
    ..SiteManifest::DEFAULTS
};

const _: () = SITE.validate();
