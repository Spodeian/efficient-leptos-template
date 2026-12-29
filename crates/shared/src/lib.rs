//! Shared site metadata, routes, and API response types.
#![warn(missing_docs)]

use serde::{Deserialize, Serialize};

/// Contact email address shown on the Contact page.
pub const CONTACT_EMAIL: &str = "hello@{{domain}}";

/// Display name of the site.
pub const BRAND_NAME: &str = "{{brand_name}}";

/// Canonical base URL of the site (no trailing slash).
pub const BASE_URL: &str = "https://{{domain}}";

/// Metadata for a single route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageDef {
    /// Stable page identifier.
    pub id: &'static str,
    /// Route path (e.g. `"/about"`).
    pub path: &'static str,
    /// Page heading and `<title>`.
    pub title: &'static str,
    /// Short meta description.
    pub description: &'static str,
    /// Whether this page appears in the primary navigation bar.
    pub in_nav: bool,
}

/// All pages in this starter.
pub const PAGES: &[PageDef] = &[
    PageDef {
        id: "home",
        path: "/",
        title: BRAND_NAME,
        description: "A clean, accessible Leptos 0.8 starter with dark/light theming.",
        in_nav: false,
    },
    PageDef {
        id: "about",
        path: "/about",
        title: "About",
        description: "About this project and how it is built.",
        in_nav: true,
    },
    PageDef {
        id: "contact",
        path: "/contact",
        title: "Contact",
        description: "How to get in touch.",
        in_nav: true,
    },
    PageDef {
        id: "privacy",
        path: "/privacy",
        title: "Privacy",
        description: "What this site stores locally and what it sends.",
        in_nav: false,
    },
    PageDef {
        id: "not-found",
        path: "/404",
        title: "Page not found",
        description: "There is no page at this address.",
        in_nav: false,
    },
];

/// Finds the page matching `path`, falling back to `not-found`.
#[must_use]
pub fn page_at(path: &str) -> Option<&'static PageDef> {
    let normalized = match path.trim_end_matches('/') {
        "" => "/",
        trimmed => trimmed,
    };
    PAGES
        .iter()
        .find(|p| p.path == normalized)
        .or_else(|| PAGES.iter().find(|p| p.id == "not-found"))
}

/// JSON response returned by `GET /api/health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    /// Service status string (always `"ok"` when healthy).
    pub status: String,
}
