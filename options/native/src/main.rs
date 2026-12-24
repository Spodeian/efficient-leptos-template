//! Starts the desktop app. Mobile starts from `run` in the library.

// No console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    native_lib::run();
}
