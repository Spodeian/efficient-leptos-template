//! The pages, pre-rendered at build time.
#![warn(missing_docs)]

use leptos::prelude::*;
use shared::{CONTACT_EMAIL, SITE};
use spodeian_leptos_ui::site::{Draft, PageMeta, SiteShell};

/// The page at `path`, or the 404 page.
#[component]
pub fn App(
    /// A path from `SITE.pages`.
    path: String,
) -> impl IntoView {
    SITE.pages.iter().find(|p| p.path == path).map(|page| {
        view! {
            <SiteShell site=&SITE current=page.path.to_string()>
                <PageMeta site=&SITE page=page />
                <h1>{page.title}</h1>
                {body(page.id)}
            </SiteShell>
        }
    })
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
        "contact" => view! {
            <p>"Email "<a href=format!("mailto:{CONTACT_EMAIL}")>{CONTACT_EMAIL}</a>"."</p>
        }
        .into_any(),
        "privacy" => view! {
            <Draft label="privacy policy">
                <p>"Say what you collect, why, where it is kept and how to ask about it."</p>
            </Draft>
        }
        .into_any(),
        _ => view! { <p><a href="/">"Go to the home page"</a></p> }.into_any(),
    }
}
