# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- The template is now `MIT OR Apache-2.0` instead of PolyForm Noncommercial. Generated projects are unchanged: they keep their own `LICENSE`.
- CI reads its pinned tool versions from `tools/tool-versions`, and `tools/local-ci.sh` notes when
  this machine has another.

### Added
- `.template.toml` and `tools/template-update.sh`: a generated project can replay later template changes into itself, with or without `include_xtask`.
- Generated projects get the shared workspace lints of `spodeian-core`.
- Generated projects get their own `CHANGELOG.md`, `ARCHITECTURE.md` and `repository`.
- `include_xtask` prompt, off by default: without it a project builds with Trunk, `wasm-bindgen` and Wrangler through `scripts/build.sh`, and has no `xtask` crate.
- `include_accounts` prompt: passkey and emailed-link sign-in, an account menu, public profile pages and their moderation routes (D1 and R2). Needs a site without a desktop or mobile app, and turns the API on.
- `egui_surfaces` prompt: an egui app at `/app/`, an example surface embedded in the home page, or both.
- `include_pwa`, `include_desktop` and `include_mobile` prompts. The desktop and mobile app is `crates/native`, a Tauri window over the built site.
- `client` prompt: `islands`, `hydrate`, `none` (a site) or `csr` (a browser-only app), and `include_api` and `ecosystem` prompts.
- End-to-end tests in every generated project (`e2e/`), and `tools/template-check.sh`, which checks, builds and browses a project for each set of options. `--files` checks every set's file list and the refused combinations in seconds, and each build must show its `client` mode and keep its WebAssembly within 110% of `tools/template-budgets.txt`.

### Changed
- **Breaking:** the template now generates a project on the Spodeian site kit (core v6.0.1, `cargo xtask`), with `brand_name`, `domain` and `forbidden_term` prompts. A generated project gets its own `LICENSE`, not the template's.
- **Breaking:** the deploy workflow publishes to Cloudflare Workers only, from `main`.

### Fixed
- A project generated with cargo-generate 0.23.10 no longer keeps the `options.rhai` hook.
- `scripts/build.sh` no longer passes `--all-features` to `wasm-opt`, which with binaryen 133 wrote WebAssembly that browsers refused to load.

### Removed
- **Breaking:** the demo app and its browser tests, the `include_cloudflare_pages` prompt and GitHub Pages deployment.

## [0.4.0] - 2026-12-01

### Added
- `include_api` prompt (asked when the Cloudflare configuration is kept, default yes): `crates/api`, a JSON API built with `axum` and served by the same Cloudflare Worker as the site, under `/api/*` only (`run_worker_first`), so pages stay static files. `GET /api/health` and `POST /api/items/summary`, with RFC 9457 problem responses, a 512 KiB body limit, a 1,000-item limit, and `no-store` / `nosniff` headers. Request and response types are in `shared::api`. `wrangler dev` now serves the site and the API together locally.
- End-to-end tests (`e2e/`, Playwright) run in CI against the built site under `wrangler dev`: rendering without JavaScript, hydration without console errors, data surviving a reload, navigation, the 404 page, axe WCAG 2 A/AA checks on every page in every theme, and the API through the Workers runtime.
- `TESTING.md`: the test layers, what each one proves, and how to run it.
- Dependabot updates the end-to-end tooling (npm, grouped).

### Changed
- spodeian-core v3.5.1 (no change for this template; it fixes a crash in egui web apps).

### Fixed
- Hydration panicked on every page of the web release, so the pre-rendered site never became interactive in production: the `<noscript>` notice sat before `<App/>` in `<body>`, where hydration starts, and browsers parse `<noscript>` content as text when scripting is on. The notice now renders inside the app with `inner_html`. The new end-to-end tests found this; the browser tests mount components directly and never hydrate the built pages.
- Text contrast below WCAG AA (4.5:1) in all four themes: primary buttons, priority badges, the version badge, the Reset button, completed items (their opacity is gone; the strike-through marks them), the green status text, and the storage warning banners, which kept a dark background and fixed colours in the light themes. New per-theme tokens `accent-text`, `danger-text`, `btn-primary-bg`, `btn-primary-hover`, `btn-primary-text` and `success-text` hold the compliant shades.
- `crates/desktop/tests/smoke_tests.rs` still expected the old product name "Leptos Desktop".

## [0.3.0] - 2026-11-30

The cargo-generate options are renamed (`include_desktop`, `include_mobile`); pass the new names with `-d`.

### Added
- `release.yml`: a `v*` tag matching the workspace version builds every release type the project includes and attaches them to a draft GitHub release (a manual run uploads them as workflow artifacts only). Web: the site as a zip. Desktop: Tauri installers for Windows, macOS (arm64, x64) and Linux. Android: an APK, signed when the `ANDROID_KEYSTORE_*` secrets are set. iOS: a simulator build. A plan job skips the parts a project left out, and one publish job creates the release so parallel jobs never race.

### Changed
- spodeian-core v3.3.0: native content stores now delete superseded data instead of keeping every version on disk.
- Storage loads every item in one IndexedDB transaction and saves all changed and removed items in one transaction each (`spodeian-cache` 1.2 batch API), instead of one sequential transaction per item.
- Service worker: `/fonts/` is served cache-first, like `/pkg/` (`_headers` already marks it immutable), and cache writes are kept alive with `waitUntil`.

### Added
- `include_mobile` prompt (asked only when the desktop runner is included): No drops the Android/iOS build scripts, mobile toolchain targets, iOS icons and the mobile CI check, which moved from `desktop.yml` to its own `mobile.yml`.
- **Edge mode** replaces `efficient-leptos-edge-template`: answering No to the Tauri prompt (`-d include_desktop=false`) generates a pure serverless edge site with no `crates/desktop`, Tauri bridge, `csr` features, Trunk shell, mobile scripts or mobile toolchain targets.
- Schema.org `WebApplication` JSON-LD and a `twitter:card` tag in every pre-rendered page (from the edge template).
- `template.yml` CI generates the template in desktop and edge modes and lints and tests both; it is not copied into generated projects.

### Fixed
- `scripts/build-web.sh` failed with "binary `wasm-bindgen` already exists" whenever an older wasm-bindgen CLI was installed (for example restored from the CI cache after a wasm-bindgen update); it now replaces it.
- `cargo tauri dev` and `cargo tauri build` failed before compiling: Tauri runs `beforeDevCommand`/`beforeBuildCommand` from `crates/`, so `--config ../../Trunk.toml` pointed outside the project. It is now `../Trunk.toml`. CI never bundled the desktop app, so this went unnoticed until the release workflow did.
- Every generated desktop app shared one Tauri identity (`com.yourdomain.appname`, "Leptos Desktop"), so their webview data folders and Android packages collided. `productName` and `identifier` now come from the project name (`com.example.<project-name>`).
- This repo's Cloudflare deploy has failed since 2026-11-28: wrangler rejected the unrendered `name = "{{project-name}}"` before reading `--name`. The deploy step now fills in the name first, and it no longer requires the repository owner to be Spodeian, so generated projects with Cloudflare secrets deploy too.
- The mobile build scripts only compiled `crates/desktop` into a bare library with cargo-ndk/`cargo build`, which nothing could load: there was no Android or Xcode project. They now run `cargo tauri android|ios init` once and `cargo tauri android|ios build` (arguments pass through), producing installable APK/AAB/IPA files.
- The About page called mobile builds "Native Desktop Webview"; it now says "Native Webview". Tauri detection reuses `spodeian_web_utils::is_tauri_desktop` instead of a local copy.
- `mobile.yml` runs clippy with warnings denied (it ran `cargo check`, which let warnings through) and also checks the iOS device target, not only the simulator.
- Generated projects failed their own `cargo fmt --check`: the Liquid tags in Rust comments left `// ` lines with a trailing space. The tags now strip it, and `template.yml` checks formatting.
- The Cloudflare deploy step in `static.yml` is skipped when the project has no `wrangler.toml` (generated with `include_cloudflare_pages=false`), instead of failing.
- `cargo generate` failed with "Substitution skipped, found invalid syntax" and created no files: workflows, `crates/shared/src/export.rs` and binary assets are now copied without Liquid substitution.
- `CHANGELOG.md`, `CONTRIBUTING.md`, `Cargo.lock` and build output are no longer copied into generated projects (moved from `exclude` to `ignore`).
- Generated projects take their own name in `wrangler.toml` and the `repository` URL instead of deploying over this template's Worker; this repo's own deploy passes `--name` from the repository name.

### Changed
- spodeian-core v3.5.0: `shared::UndoStack` is now `spodeian_persist::UndoStack` (the same type the egui template uses) instead of a local copy, and `tauri_bridge::invoke_tauri_command` is now `spodeian_web_utils::invoke_tauri_command`, which returns `WebUtilsError` instead of `String` errors. `crates/app` no longer depends on `wasm-bindgen-futures`. Android and iOS logs now reach logcat and os_log.
- `tauri.conf.json` no longer repeats the version: Tauri reads it from `crates/desktop/Cargo.toml`, which inherits the workspace version.
- The desktop prompt is named `include_desktop` (was `include_tauri_desktop`), matching `efficient-egui-template`.
- Desktop-only CI (CSR lint, CSR browser tests, Android/iOS checks) moved to `desktop.yml`, which edge-mode projects do not get; `ci.yml` browser tests now run the `hydrate` build.
- `scripts/build-web.sh` also requires `_headers`, `sw.js` and `manifest.json` when the project ships them (from the edge template).
- `template-scaffold-check` CI now runs real `cargo generate` (defaults and every option off) instead of deleting crates to simulate it.
- Lint policy lives in `[workspace.lints]` (`unsafe_code = "deny"`, `clippy::unwrap_used = "warn"`) with `clippy.toml` allowing unwraps in tests; `missing_docs` stays on each library crate root.
- `escape_html` and the BSON import reuse `spodeian-export` instead of local copies.
- `base64` pinned to 0.22 to match spodeian-core, so builds carry one copy; Dependabot skips its minor/major bumps.

### Removed
- Unused dependencies: direct `miniz_oxide`, and core crates no crate called.

## [0.2.3] - 2026-11-18

### Added
- `spodeian-parallel` integration in `crates/shared` and `crates/desktop` powering multi-threaded Rayon sweeps on native/SSR/Tauri and seamless sequential SIMD128 loops on `wasm32` (`sample_points`, `batch_harmonic_sweep`).
- Bundled WebGPU WGSL compute shader (`PARAMETRIC_HARMONIC_WGSL_SHADER`), parity reference (`evaluate_harmonic_wgsl_cpu_reference`), and `ComputeRuntimeSummary` exposed in both `AnalyticsPage` and `AboutPage`.
- Typed Tauri v2 backend IPC commands (`desktop_runtime_summary` and `compute_harmonic_sweep_native`) in `crates/desktop/src/lib.rs`, plus `runtime_environment_label()` and async `invoke_tauri_command()` in `crates/app/src/tauri_bridge.rs`.
- Dedicated [`ARCHITECTURE.md`](ARCHITECTURE.md) and 3-template comparison table in [`README.md`](README.md).

## [0.2.2] - 2026-11-18

### Added
- `AppPage::Analytics` (`/analytics`) route with an SSR-safe reactive priority breakdown SVG bar chart and interactive damped harmonic waveform explorer (`ParametricPreviewConfig`).
- Self-contained SVG (`export_to_svg`), printable HTML (`export_to_printable_html`), and compressed `#state=<base64url>` shareable URL hash (`encode_shareable_url_hash` / `decode_shareable_url_hash`) interchange, plus standalone `ItemCollection` JSON import fallback and async `write_clipboard_text` confirmation in `ExportModal`.
- Bounded 64-step `UndoStack<ItemCollection>` (`Ctrl+Z` / `Ctrl+Y` and navbar Undo/Redo controls), `"Clear Completed"` batch action, searchable `CommandPaletteModal` (`Ctrl+K` / `Cmd+K`), and `tauri_bridge::is_tauri_desktop()` runtime detection.
- Automated `sitemap.xml` and `robots.txt` generation in `crates/ssg`, runnable `crates/shared/examples/state_interchange_and_report.rs`, pre-paint dyslexia synchronization (`THEME_PREPAINT_SCRIPT`), `<noscript>` fallback, and OpenGraph + canonical link metadata in `PageMeta`.

### Changed
- Fixed pre-paint dyslexia FOUT across SSR (`shell.rs`) and Desktop CSR (`index.html`), replaced emoji theme glyphs with inline SVGs, and applied `trap_tab_within_element` focus trapping across all modal dialogs.
- Fixed `cargo-generate.toml` (`crates/desktop` conditional), switched workspace `members = ["crates/*"]` and synced crate/Tauri versions to `0.2.2`, enabled `#![warn(missing_docs)]` and `#![warn(clippy::unwrap_used)]` on `shared` and `app`, and expanded CI (>2 MB file check, `RUSTDOCFLAGS="-D warnings"`, examples/benches, `analytics.html`/`sitemap.xml`/`robots.txt` build assertions, and `template-scaffold-check`).

## [0.2.0] - 2026-11-14

### Added
- `AppState::schema_version` (`CURRENT_SCHEMA_VERSION = 1`) backed by `spodeian_persist::StateMigrator` for forward-compatible JSON snapshots and legacy unversioned payload upgrades.
- Recoverable `<ErrorBoundary>` around application routes with `ErrorFallbackView` (`role="alert"`, details list, and reactive reset action).
- Interactive `cargo-generate.toml` configuration supporting optional Tauri v2 desktop, offline PWA, and Cloudflare Pages scaffolding.
- `.github/dependabot.yml` automation for weekly `cargo` and `github-actions` updates.
- Property-based tests (`proptest`) covering versioned JSON/BSON serialization, legacy schema migration, RFC 4180 CSV round-trips, and theme cycle normalization, plus SSR component tests for `ErrorFallbackView` and `AboutPage`.

### Changed
- Deduplicated static site generation (`crates/ssg`), DOM theme/dyslexia bridges, modal focus trapping, telemetry KPI cards, and PWA diagnostics onto `spodeian-core` (`spodeian-web-utils::pwa`, `spodeian-persist`, and `spodeian-leptos-ui`).
- Replaced the hardcoded `"Version 0.1.0"` badge in `AboutPage` with dynamic `env!("CARGO_PKG_VERSION")`.

## [0.1.0] - 2026-08-18

### Added
- Initial multi-crate Leptos 0.8 + Tauri v2 + Cloudflare Pages template with static SSR + hydration, Trunk desktop CSR, `spodeian-cache` persistence, WCAG AA contrast verification, and offline PWA support.
