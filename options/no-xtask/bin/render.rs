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
    use shared::SITE;
    use spodeian_leptos_ui::site::render_document;

    pub fn main() -> std::io::Result<()> {
        let out = PathBuf::from(
            std::env::args_os()
                .nth(1)
                .unwrap_or_else(|| "dist/public".into()),
        );
        let head = head();
        let mut sitemap = String::new();
        for page in SITE.pages {
            let path = page.path.to_string();
            let html = render_document(&SITE, &head, move || view! { <App path=path /> });
            let name = match page.path.trim_matches('/') {
                "" => "index",
                name => name,
            };
            let file = out.join(format!("{name}.html"));
            if let Some(folder) = file.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(file, html)?;
            if let Some(priority) = page.sitemap {
                sitemap.push_str(&format!(
                    "<url><loc>{}{}</loc><priority>{priority}</priority></url>",
                    SITE.base_url, page.path
                ));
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

    /// The `<head>` tags every page shares.
    fn head() -> String {
        let head = concat!(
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
