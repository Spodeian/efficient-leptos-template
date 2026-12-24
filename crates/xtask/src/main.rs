//! Build, check and deploy the site with `spodeian-site`'s pipeline.

use std::path::Path;
use std::process::ExitCode;

use app::App;
use leptos::config::LeptosOptions;
use leptos::prelude::*;
use shared::SITE;
use spodeian_leptos_ui::site::render_document;
use spodeian_site::build::pipeline::Error;
use spodeian_site::build::xtask::{XtaskConfig, main_with};
use spodeian_site::manifest::PageDef;

fn render(page: &PageDef) -> Result<String, Error> {
    // Leptos's own island loader, which every page with islands must carry.
    let options = LeptosOptions::builder().output_name("web").build();
    let loader = view! { <HydrationScripts options islands=true /> }.to_html();
    let head = format!(
        "<link rel=\"stylesheet\" href=\"/kit.css\"><link rel=\"stylesheet\" href=\"/site.css\">\
         <link rel=\"icon\" type=\"image/svg+xml\" href=\"/favicon.svg\">{loader}"
    );
    let path = page.path.to_string();
    Ok(render_document(
        &SITE,
        &head,
        move || view! { <App path=path /> },
    ))
}

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap_or_else(|| Path::new("."));
    let mut config = XtaskConfig::new(root, &SITE, &[]);
    config.css_path = root.join("public/kit.css");
    match main_with(&config, render) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::render;
    use shared::SITE;

    #[test]
    fn renders_every_page_with_its_title() {
        for page in SITE.pages {
            let html = render(page).unwrap_or_default();
            assert!(html.contains("<title>"), "{}", page.path);
            assert!(html.contains(page.title), "{}", page.path);
        }
    }
}
