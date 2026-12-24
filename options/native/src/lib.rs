//! The desktop and mobile app: the built site, bundled into a Tauri window.
//!
//! The app has no server of its own. Pages and code that run in the browser work offline;
//! anything that calls `/api` needs the deployed site's address.
#![cfg(not(target_arch = "wasm32"))]

/// Opens the window and runs until it is closed.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    spodeian_telemetry::init_default();
    // `mailto:`, `tel:` and new-tab links open in the system's programs.
    let app = tauri::Builder::default().plugin(tauri_plugin_opener::init());
    if let Err(e) = app.run(tauri::generate_context!()) {
        tracing::error!("the app stopped: {e}");
    }
}
