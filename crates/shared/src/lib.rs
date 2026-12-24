//! Everything the site is: its pages, navigation and API routes.
#![warn(missing_docs)]

use spodeian_site::manifest::{
    Brand, Link, LinkGroup, Nav, PageDef, Render, SiteKind, SiteManifest, page,
};
use spodeian_tokens::ThemeMode;

mod accounts;
mod api;
mod ecosystem;
mod surfaces;
pub use api::*;

/// Where visitors write, and where enquiries go unless `ENQUIRY_TO` says otherwise.
pub const CONTACT_EMAIL: &str = "hello@{{domain}}";

/// The site's pages, in the order they are built.
pub const PAGES: &[PageDef] = accounts::pages!(
    page(
        "home",
        "/",
        "{{brand_name}}",
        "What {{brand_name}} offers, who it is for and how to get started.",
    )
    .label("Home")
    .sitemap("1.0")
    .render(RENDER),
    page(
        "about",
        "/about",
        "About",
        "About {{brand_name}}: who we are, how we work and why to trust us.",
    )
    .nav(Nav::Primary)
    .sitemap("0.8")
    .render(RENDER),
    page(
        "contact",
        "/contact",
        "Contact",
        "Get in touch with {{brand_name}} by email with a question or a booking.",
    )
    .nav(Nav::Primary)
    .sitemap("0.8")
    .render(RENDER),
    page(
        "privacy",
        "/privacy",
        "Privacy",
        "How {{brand_name}} collects, uses and looks after your information.",
    )
    .nav(Nav::FooterOnly)
    .sitemap("0.3")
    .render(RENDER),
    page(
        "not-found",
        "/404",
        "Page not found",
        "There is no page at this address. Return home or get in touch.",
    )
    .render(RENDER),
);

/// An app draws its own pages; a site's are pre-rendered.
const RENDER: Render = if matches!("{{client}}".as_bytes(), b"csr") {
    Render::Browser
} else {
    Render::Build
};

/// The manifest that drives routes, navigation, metadata and guard rules.
pub const SITE: SiteManifest = SiteManifest {
    id: "{{project-name}}",
    brand: Brand {
        name: "{{brand_name}}",
        accent: "#2F6F6A",
        time_zone: "Australia/Melbourne",
        ..Brand::EMPTY
    },
    base_url: "https://{{domain}}",
    pages: PAGES,
    api: API_ROUTES,
    footer: surfaces::footer!(LinkGroup {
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
    }),
    accounts: accounts::ACCOUNTS,
    egui: surfaces::SURFACES,
    kind: SiteKind::Brochure,
    ecosystem: ecosystem::ECOSYSTEM,
    default_theme: ThemeMode::Light,
    ..SiteManifest::DEFAULTS
};

const _: () = SITE.validate();
