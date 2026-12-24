//! One of the spodeian.trade projects: preferences are shared through a cookie.

use spodeian_site::manifest::Ecosystem;

pub const ECOSYSTEM: Option<&Ecosystem> = Some(&Ecosystem {
    hub_url: "https://spodeian.trade",
    cookie_domain: ".spodeian.trade",
    // List the sibling apps to link between them.
    entries: &[],
});
