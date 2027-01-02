//! Hydrates a pre-rendered page.

/// Called by Leptos's loader once the bundle is in.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use app::App;
    console_error_panic_hook::set_once();
    let path = leptos::prelude::window()
        .location()
        .pathname()
        .unwrap_or_default();
    leptos::mount::hydrate_body(move || leptos::view! { <App path=path.clone() /> });
}
