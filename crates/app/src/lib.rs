//! Standalone Leptos 0.8 application shell and pages.
#![warn(missing_docs)]
#![allow(clippy::must_use_candidate)]

use leptos::prelude::*;
use leptos_meta::{Meta, Title, provide_meta_context};
use shared::{BRAND_NAME, CONTACT_EMAIL, PAGES, page_at};

/// Interactive theme toggle button.
///
/// Compiled as a Leptos island when `client = "islands"` so pre-rendered pages
/// only ship JavaScript for this control. Persists choice in `localStorage`.
#[cfg_attr(feature = "islands", island)]
#[cfg_attr(not(feature = "islands"), component)]
pub fn ThemeToggle() -> impl IntoView {
    let dark = RwSignal::new(false);

    Effect::new(move |_| {
        if let Some(el) = document().document_element() {
            let is_dark = el.get_attribute("data-theme").as_deref() == Some("dark");
            dark.set(is_dark);
        }
    });

    let on_click = move |_| {
        let next = !dark.get_untracked();
        dark.set(next);
        let value = if next { "dark" } else { "light" };
        if let Some(el) = document().document_element() {
            let _ = el.set_attribute("data-theme", value);
        }
        #[cfg(target_arch = "wasm32")]
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item("theme", value);
        }
    };

    view! {
        <button
            type="button"
            class="theme-toggle"
            aria-pressed=move || dark.get().to_string()
            on:click=on_click
        >
            {move || if dark.get() { "Light theme" } else { "Dark theme" }}
        </button>
    }
}

/// Root application component rendering the page for `path` (or the 404 page).
#[component]
pub fn App(
    /// Request path, with or without a trailing slash.
    path: String,
) -> impl IntoView {
    provide_meta_context();
    let page = page_at(&path);
    let current_path = page.map_or("/", |p| p.path);

    view! {
        <div class="site-shell">
            <a href="#main-content" class="skip-link">
                "Skip to main content"
            </a>
            <header class="site-header">
                <a href="/" class="brand">
                    {BRAND_NAME}
                </a>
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
                <ThemeToggle />
            </header>
            <main id="main-content" tabindex="-1">
                {page
                    .map(|p| {
                        let title_text = if p.title == BRAND_NAME {
                            BRAND_NAME.to_string()
                        } else {
                            format!("{} — {BRAND_NAME}", p.title)
                        };
                        view! {
                            <Title text=title_text />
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
            <p>"API status endpoint: " <a href="/api/health">"/api/health"</a></p>
        }
        .into_any(),
        "contact" => view! { <p>"Email " <a href=format!("mailto:{CONTACT_EMAIL}")>{CONTACT_EMAIL}</a> "."</p> }
        .into_any(),
        "privacy" => view! { <p>"Replace this text with your privacy policy."</p> }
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
