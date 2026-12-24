//! The app draws itself in the browser, so no page is rendered here. The pipeline still asks
//! for a renderer, for any page marked `Render::Build`.

use shared::SITE;
use spodeian_site::build::finalise::default_page_html;
use spodeian_site::build::pipeline::Error;
use spodeian_site::manifest::PageDef;

pub fn render(page: &PageDef) -> Result<String, Error> {
    Ok(default_page_html(&SITE, page))
}
