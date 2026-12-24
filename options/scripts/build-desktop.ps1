# Builds the Windows installers with the Tauri CLI.
# Arguments go to `cargo tauri build`, e.g. `--bundles nsis`.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

cargo tauri --version 2>$null
if ($LASTEXITCODE -ne 0) {
    cargo install tauri-cli --version "^2" --locked
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

cargo tauri build @args
exit $LASTEXITCODE
