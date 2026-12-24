//! Where the embedded egui surface goes.

use leptos::prelude::*;
use shared::SITE;
use spodeian_leptos_ui::site::EguiSurface;

/// The surface a page embeds, if any.
pub(crate) fn body(id: &str) -> Option<AnyView> {
    (id == "home").then(|| view! { <EguiSurface site=&SITE name="example" /> }.into_any())
}
