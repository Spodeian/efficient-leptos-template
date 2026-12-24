//! The desktop and mobile app: the built site, bundled into a Tauri window.
//!
//! The app has no server of its own. Pages and code that run in the browser work offline;
//! anything that calls `/api` needs the deployed site's address.
#![cfg(not(target_arch = "wasm32"))]

use tauri_plugin_opener::OpenerExt;

/// Whether a link leaves the app, so the system's own program should open it. The app's pages are
/// `tauri://localhost`, or `http://tauri.localhost` on Windows and Android.
fn leaves_app(url: &tauri::Url) -> bool {
    match url.scheme() {
        "mailto" | "tel" => true,
        "http" | "https" => !matches!(url.host_str(), Some("localhost" | "tauri.localhost")),
        _ => false,
    }
}

/// Opens the window and runs until it is closed.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    spodeian_telemetry::init_default();
    let links = tauri::plugin::Builder::<tauri::Wry>::new("outside-links")
        .on_navigation(|webview, url| {
            if !leaves_app(url) {
                return true;
            }
            // Through the plugin, not its free `open_url`, which cannot open anything on mobile.
            if let Err(e) = webview.opener().open_url(url.as_str(), None::<&str>) {
                tracing::warn!("cannot open {url}: {e}");
            }
            false
        })
        .build();
    // The opener plugin handles new-tab links, which are not navigations of this window.
    let app = tauri::Builder::default()
        .plugin(links)
        .plugin(tauri_plugin_opener::init());
    if let Err(e) = app.run(tauri::generate_context!()) {
        tracing::error!("the app stopped: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::leaves_app;

    #[test]
    fn only_outside_links_leave_the_app() {
        for (url, leaves) in [
            ("mailto:a@example.com", true),
            ("tel:+10000000000", true),
            ("https://example.com/", true),
            ("tauri://localhost/about", false),
            ("http://tauri.localhost/about", false),
        ] {
            assert_eq!(url.parse().map(|u| leaves_app(&u)), Ok(leaves), "{url}");
        }
    }
}
