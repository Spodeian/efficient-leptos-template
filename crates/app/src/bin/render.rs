//! Writes each page and the sitemap into the folder given as the first argument.

// `scripts/build.sh` runs this with `ssr`. Cargo builds it in every other mode too, so it
// does nothing there rather than needing a `[[bin]]` entry.
fn main() -> std::io::Result<()> {
    #[cfg(feature = "ssr")]
    render::main()?;
    Ok(())
}

#[cfg(feature = "ssr")]
mod render {
    use std::path::PathBuf;

    use app::App;
    // {%- if client != "none" %}
    use leptos::config::LeptosOptions;
    // {%- endif %}
    use leptos::prelude::*;
    use shared::{BASE_URL, BRAND_NAME, PAGES};

    pub fn main() -> std::io::Result<()> {
        let out = PathBuf::from(
            std::env::args_os()
                .nth(1)
                .unwrap_or_else(|| "dist/public".into()),
        );
        let head = head();
        let mut sitemap = String::new();
        for page in PAGES {
            let path = page.path.to_string();
            let title = if page.title == BRAND_NAME {
                BRAND_NAME.to_string()
            } else {
                format!("{} — {BRAND_NAME}", page.title)
            };
            let body = view! { <App path=path /> }.to_html();
            let html = format!(
                "<!doctype html><html lang=\"en\"><head>\
                 <meta charset=\"utf-8\">\
                 <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
                 <title>{title}</title>\
                 <meta name=\"description\" content=\"{desc}\">\
                 <link rel=\"canonical\" href=\"{BASE_URL}{route}\">\
                 {head}\
                 </head><body>{body}</body></html>",
                title = escape_attr(&title),
                desc = escape_attr(page.description),
                route = page.path,
            );
            let name = match page.path.trim_matches('/') {
                "" => "index",
                name => name,
            };
            let file = out.join(format!("{name}.html"));
            if let Some(folder) = file.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(file, html)?;
            if page.id != "not-found" {
                sitemap.push_str(&format!("<url><loc>{BASE_URL}{}</loc></url>", page.path));
            }
        }
        std::fs::write(
            out.join("sitemap.xml"),
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
                 <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{sitemap}</urlset>"
            ),
        )
    }

    fn escape_attr(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    /// The `<head>` tags every page shares.
    fn head() -> String {
        let head = concat!(
            // {%- if client != "none" %}
            "<script>(function(){try{var t=localStorage.getItem('theme')||(matchMedia('(prefers-color-scheme:dark)').matches?'dark':'light');document.documentElement.dataset.theme=t;}catch(e){}})();</script>",
            // {%- endif %}
            "<link rel=\"stylesheet\" href=\"/kit.css\">",
            "<link rel=\"stylesheet\" href=\"/site.css\">",
            "<link rel=\"icon\" type=\"image/svg+xml\" href=\"/favicon.svg\">",
            // {%- if include_pwa %}
            "<link rel=\"manifest\" href=\"/manifest.json\">",
            "<script src=\"/pwa.js\" defer></script>",
            // {%- endif %}
        )
        .to_string();
        // {%- if client != "none" %}
        // Leptos's own loader for the browser bundle that `wasm-bindgen` writes to `/pkg`.
        let options = LeptosOptions::builder().output_name("web").build();
        let islands = matches!("{{client}}", "islands");
        let head = head + &view! { <HydrationScripts options islands /> }.to_html();
        // {%- endif %}
        head
    }
}
