//! The whole app runs in the browser; Trunk builds it into `index.html`.

use app::App;
use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    // {%- unless include_xtask %}
    apply_preferences();
    // {%- endunless %}
    let path = window().location().pathname().unwrap_or_default();
    leptos::mount::mount_to_body(move || view! { <App path=path.clone() /> });
}
// {%- unless include_xtask %}

/// The kit's scripts for saved display choices; its xtask would write them into `index.html`.
fn apply_preferences() {
    let Some(head) = document().head() else {
        return;
    };
    for text in [
        spodeian_site::prefs::head_script(&shared::SITE),
        spodeian_site::prefs::controls_script(&shared::SITE),
    ] {
        if let Ok(script) = document().create_element("script") {
            script.set_text_content(Some(&text));
            let _ = head.append_child(&script);
        }
    }
}
// {%- endunless %}
