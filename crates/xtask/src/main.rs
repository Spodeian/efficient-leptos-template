//! Build, check and deploy the site with `spodeian-site`'s pipeline.
#![allow(clippy::print_stdout, clippy::print_stderr)] // A command line tool.

use std::path::Path;
use std::process::ExitCode;

use shared::SITE;
use spodeian_site::build::xtask::{XtaskConfig, main_with};
use spodeian_site::manifest::{GuardRules, SiteManifest};

// {%- if client != "csr" %}
mod head;
// {%- endif %}
mod render;

/// The site with its guard rules, which stay here: `SITE` is also built into the browser bundle,
/// where the forbidden terms would be published and then fail their own check.
const CHECKED: SiteManifest = SiteManifest {
    guard: GuardRules {
        // Terms that must never appear on the site.
        forbidden: &["{{forbidden_term}}"],
        ..GuardRules::NONE
    },
    ..SITE
};

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap_or_else(|| Path::new("."));
    let mut config = XtaskConfig::new(root, &CHECKED, &[]);
    config.css_path = root.join("public/kit.css");
    match main_with(&config, render::render) {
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
    use super::render::render;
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
