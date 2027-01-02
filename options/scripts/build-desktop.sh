#!/usr/bin/env bash
# Builds the desktop installers for this computer's system with the Tauri CLI.
# Linux needs the WebKitGTK development packages (see .github/workflows/release.yml).
# Arguments go to `cargo tauri build`, e.g. `--bundles deb`.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! cargo tauri --version &> /dev/null; then
    echo "[*] Installing tauri-cli..."
    cargo install tauri-cli --version "^2" --locked
fi

cargo tauri build "$@"
echo "[+] Desktop build complete: target/release/bundle/"
