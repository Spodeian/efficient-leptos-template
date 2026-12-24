//! The pages.
#![warn(missing_docs)]
// As in `spodeian-leptos-ui`: `view!` always uses what a component returns.
#![allow(clippy::must_use_candidate)]

mod accounts;
mod surfaces;

use leptos::prelude::*;
use shared::{CONTACT_EMAIL, SITE};
use spodeian_leptos_ui::site::{Draft, PageMeta, SiteShell};
use spodeian_site::manifest::PageDef;

/// The page at `path`, or the 404 page.
#[component]
pub fn App(
    /// The address's path, with or without a trailing slash.
    path: String,
) -> impl IntoView {
    page_at(&path).map(|page| {
        view! {
            <SiteShell site=&SITE current=page.path.to_string()>
                <PageMeta site=&SITE page=page />
                {accounts::menu()}
                <h1>{page.title}</h1>
                {body(page.id)}
                {accounts::body(page.id)}
                {surfaces::body(page.id)}
            </SiteShell>
        }
    })
}

/// The page served at `path`; an unknown address gets the 404 page, as the server sends it.
fn page_at(path: &str) -> Option<&'static PageDef> {
    let path = match path.trim_end_matches('/') {
        "" => "/",
        trimmed => trimmed,
    };
    SITE.pages
        .iter()
        .find(|p| p.path == path)
        .or_else(|| SITE.pages.iter().find(|p| p.id == "not-found"))
}

/// Replace each draft with real copy: a production build refuses to compile while one is left.
fn body(id: &str) -> AnyView {
    match id {
        "home" => view! {
            <Draft label="home copy">
                <p>"Say what you offer, who it is for and what to do next."</p>
            </Draft>
        }
        .into_any(),
        "about" => view! {
            <Draft label="about copy">
                <p>"Say who you are and why people can trust you."</p>
            </Draft>
        }
        .into_any(),
        "contact" => view! { <p>"Email "<a href=format!("mailto:{CONTACT_EMAIL}")>{CONTACT_EMAIL}</a>"."</p> }
        .into_any(),
        "privacy" => view! {
            <Draft label="privacy policy">
                <p>"Say what you collect, why, where it is kept and how to ask about it."</p>
            </Draft>
        }
        .into_any(),
        "not-found" => view! {
            <p>
                <a href="/">"Go to the home page"</a>
            </p>
        }.into_any(),
        // Pages an option adds draw themselves.
        _ => ().into_any(),
    }
}

#[cfg(test)]
mod tests {
    use super::page_at;

    #[test]
    fn finds_pages_and_falls_back_to_not_found() {
        let id = |path| page_at(path).map(|p| p.id);
        assert_eq!(id(""), Some("home"));
        assert_eq!(id("/about/"), Some("about"));
        assert_eq!(id("/nowhere"), Some("not-found"));
    }
}
