//! Pre-renders each page. Nothing runs in the browser.

use crate::head::head;
use app::App;
use leptos::prelude::*;
use shared::SITE;
use spodeian_leptos_ui::site::render_document;
use spodeian_site::build::pipeline::Error;
use spodeian_site::manifest::PageDef;

pub fn render(page: &PageDef) -> Result<String, Error> {
    let head = head();
    let path = page.path.to_string();
    Ok(render_document(
        &SITE,
        &head,
        move || view! { <App path=path /> },
    ))
}
