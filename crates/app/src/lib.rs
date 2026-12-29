//! Standalone Leptos 0.8 application shell and pages.
#![warn(missing_docs)]
#![allow(clippy::must_use_candidate)]

use leptos::prelude::*;
use leptos_meta::{Meta, Title, provide_meta_context};
use shared::{BRAND_NAME, CONTACT_EMAIL, PAGES, page_at};

/// Root application component rendering the page for `path` (or the 404 page).
#[component]
pub fn App(
    /// Request path, with or without a trailing slash.
    path: String,
) -> impl IntoView {
    provide_meta_context();
    let dark = RwSignal::new(false);
    let page = page_at(&path);
    let current_path = page.map_or("/", |p| p.path);

    view! {
        <div class="site-shell" data-theme=move || if dark.get() { "dark" } else { "light" }>
            <a href="#main-content" class="skip-link">"Skip to main content"</a>
            <header class="site-header">
                <a href="/" class="brand">{BRAND_NAME}</a>
                <nav aria-label="Primary">
                    <ul>
                        {PAGES
                            .iter()
                            .filter(|p| p.in_nav)
                            .map(|p| {
                                view! {
                                    <li>
                                        <a
                                            href=p.path
                                            aria-current=(p.path == current_path).then_some("page")
                                        >
                                            {p.title}
                                        </a>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </nav>
                <button
                    type="button"
                    class="theme-toggle"
                    aria-pressed=move || dark.get().to_string()
                    on:click=move |_| dark.update(|v| *v = !*v)
                >
                    {move || if dark.get() { "Light theme" } else { "Dark theme" }}
                </button>
            </header>
            <main id="main-content" tabindex="-1">
                {page.map(|p| {
                    view! {
                        <Title text=format!("{} — {BRAND_NAME}", p.title) />
                        <Meta name="description" content=p.description />
                        <h1>{p.title}</h1>
                        {body(p.id)}
                    }
                })}
            </main>
            <footer class="site-footer">
                <p>
                    <a href="/privacy">"Privacy"</a>
                    " · © "
                    {BRAND_NAME}
                </p>
            </footer>
        </div>
    }
}

fn body(id: &str) -> AnyView {
    match id {
        "home" => view! {
            <p>"A standalone Leptos 0.8 starter with zero private dependencies."</p>
            <p>
                <a href="/about">"Learn more"</a>
            </p>
        }
        .into_any(),
        "about" => view! {
            <p>"Built with Rust, Leptos 0.8, and an optional Cloudflare Worker API."</p>
        }
        .into_any(),
        "contact" => view! {
            <p>
                "Email "
                <a href=format!("mailto:{CONTACT_EMAIL}")>{CONTACT_EMAIL}</a>
                "."
            </p>
        }
        .into_any(),
        "privacy" => view! {
            <p>"Replace this text with your privacy policy."</p>
        }
        .into_any(),
        _ => view! {
            <p>
                <a href="/">"Go to the home page"</a>
            </p>
        }
        .into_any(),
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
