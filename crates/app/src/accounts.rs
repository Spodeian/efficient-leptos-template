//! No visitor accounts, so nothing to draw for them.

use leptos::prelude::*;

/// The account menu shown on every page.
pub(crate) const fn menu() -> Option<AnyView> {
    None
}

/// The body of a page accounts add.
pub(crate) const fn body(_id: &str) -> Option<AnyView> {
    None
}
