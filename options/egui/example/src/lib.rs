//! An egui surface embedded in the home page.
#![cfg(target_arch = "wasm32")]

use wasm_bindgen::prelude::*;

/// Called by the page's loader with the canvas the page placed.
#[wasm_bindgen]
pub async fn start(canvas_id: String) -> Result<(), JsValue> {
    let mut clicks = 0;
    spodeian_ui::web::run_surface(canvas_id, &shared::SITE, move |ui| {
        if ui.button("Count").clicked() {
            clicks += 1;
        }
        ui.label(format!("Clicked {clicks} times"));
    })
    .await
}
