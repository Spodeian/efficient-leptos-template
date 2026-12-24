//! Tauri's build script.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32") {
        return;
    }
    // `generate_context!` reads this folder at compile time, so checks and tests need it
    // to exist before the site has been built.
    if let Err(e) = std::fs::create_dir_all("../../dist/public") {
        println!("cargo::error=cannot create dist/public: {e}");
    }
    tauri_build::build();
}
