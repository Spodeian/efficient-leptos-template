//! Pre-renders each page, with Leptos's loader for the browser bundle.

use crate::head::head;
use app::App;
use leptos::config::LeptosOptions;
use leptos::prelude::*;
use shared::SITE;
use spodeian_leptos_ui::site::render_document;
use spodeian_site::build::pipeline::Error;
use spodeian_site::manifest::PageDef;

pub fn render(page: &PageDef) -> Result<String, Error> {
    // Leptos's own loader: it hydrates the islands, or the whole page.
    let options = LeptosOptions::builder().output_name("web").build();
    let islands = matches!("{{client}}", "islands");
    let loader = view! { <HydrationScripts options islands /> }.to_html();
    let head = head() + &loader;
    let path = page.path.to_string();
    Ok(render_document(
        &SITE,
        &head,
        move || view! { <App path=path /> },
    ))
}
