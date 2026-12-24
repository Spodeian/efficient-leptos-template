//! The `<head>` tags every pre-rendered page shares.

// `include_pwa`, as answered when the project was generated.
const PWA: bool = !matches!("{{include_pwa}}".as_bytes(), b"false");

/// The stylesheets and icon, then the web app manifest and service worker if there is one.
pub fn head() -> String {
    let mut head = String::from(
        "<link rel=\"stylesheet\" href=\"/kit.css\">\
         <link rel=\"stylesheet\" href=\"/site.css\">\
         <link rel=\"icon\" type=\"image/svg+xml\" href=\"/favicon.svg\">",
    );
    if PWA {
        head.push_str(
            "<link rel=\"manifest\" href=\"/manifest.json\">\
             <script src=\"/pwa.js\" defer></script>",
        );
    }
    head
}
