//! The egui app at `/app/`, with the site's shell and accessibility bridge.

#[cfg(target_arch = "wasm32")]
mod app {
    use eframe::egui;
    use eframe::wasm_bindgen::JsCast as _;
    use spodeian_ui::site::{self, SiteUiState};

    #[derive(Default)]
    struct App {
        shell: SiteUiState,
        clicks: u32,
    }

    impl eframe::App for App {
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            site::apply_prefs(ui.ctx(), &shared::SITE, &self.shell.prefs);
            egui::CentralPanel::default().show(ui, |ui| {
                site::site_top_bar(ui, &shared::SITE, &mut self.shell);
                site::about_window(ui.ctx(), &shared::SITE, &mut self.shell.about_open);
                ui.heading(shared::SITE.brand.name);
                if ui.button("Count").clicked() {
                    self.clicks += 1;
                }
                ui.label(format!("Clicked {} times", self.clicks));
            });
        }
    }

    pub(crate) fn start() {
        wasm_bindgen_futures::spawn_local(async {
            let canvas = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("egui_canvas"))
                .and_then(|el| el.dyn_into::<web_sys::HtmlCanvasElement>().ok());
            let Some(canvas) = canvas else {
                web_sys::console::error_1(&"index.html has no #egui_canvas".into());
                return;
            };
            let started = eframe::WebRunner::new()
                .start(
                    canvas,
                    eframe::WebOptions::default(),
                    Box::new(|cc| {
                        // Screen readers can't see inside a canvas: mirror the AccessKit tree.
                        spodeian_ui::web::install_accesskit(&cc.egui_ctx, "egui_canvas");
                        Ok(Box::<App>::default())
                    }),
                )
                .await;
            if let Err(error) = started {
                web_sys::console::error_1(&error);
            }
        });
    }
}

// Off wasm the body is empty, which is all the lint sees.
#[allow(clippy::missing_const_for_fn)]
fn main() {
    #[cfg(target_arch = "wasm32")]
    app::start();
}
