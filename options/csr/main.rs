//! The whole app runs in the browser; Trunk builds it into `index.html`.

use app::App;
use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    let path = window().location().pathname().unwrap_or_default();
    leptos::mount::mount_to_body(move || view! { <App path=path.clone() /> });
}
