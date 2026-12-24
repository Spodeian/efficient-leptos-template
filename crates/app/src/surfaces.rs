//! No embedded egui surface.

use leptos::prelude::*;

/// The surface a page embeds, if any.
pub(crate) const fn body(_id: &str) -> Option<AnyView> {
    None
}
