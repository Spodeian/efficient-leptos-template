# Architecture

A generated project is a standalone Leptos 0.8 workspace with zero private dependencies, dual-licensed `MIT OR Apache-2.0`.

| Crate | Holds | Left out when |
|---|---|---|
| `shared` | Site metadata, route definitions, and shared API types | never |
| `app` | The pages, accessible shell, and (for non-CSR) `src/bin/render.rs` | never |
| `web` | Starts the browser bundle | `client = none` |
| `api` | The Cloudflare Worker behind `/api/*` | `include_api = false` |
| `native` | The desktop and mobile app: the built site in a Tauri window | neither `include_desktop` nor `include_mobile` |

## How a project is made from this repo

The tree as committed is the `islands` + API variant, so it compiles here as it is.

- **Whole files** that differ by choice are in `options/`; `generated.rhai` moves the chosen ones into
  place, deletes what the choice leaves out, then deletes `options/`.
- **A few lines** that differ are inside Liquid tags written in comments (`Cargo.toml` and Rust
  files), or are Liquid inside a string (`wrangler.toml`).

Prefer a whole file to tags. `tools/template-check.sh` proves each set of options, and
`tools/template-files.sh` lists the files a set may hold, so add a new file there too.

## Build pipeline

`scripts/build.sh` runs Trunk (for `csr`), `wasm-bindgen`, `wasm-opt`, and `worker-build` (for
`include_api`); `crates/app/src/bin/render.rs` writes the pre-rendered pages and the sitemap.

## Modes

| `client` | Pages | Browser bundle |
|---|---|---|
| `islands` | Pre-rendered | Hydrates `#[island]` components only |
| `hydrate` | Pre-rendered | Hydrates the whole page |
| `none` | Pre-rendered | None |
| `csr` | Drawn in the browser | The whole app, built by Trunk |

## The app and offline use

`native` bundles `dist/public`, the same files the site serves, so it needs no second build of the
pages. It has no server: anything that calls `/api` needs the deployed site's address. Its
`build.rs` creates `dist/public` so checks and tests compile before the first site build.

With `include_pwa`, `public/sw.js` keeps a copy of visited pages and `public/pwa.js` registers it
(not inside the app).

Forbidden terms live in `scripts/forbidden.txt`, which `scripts/build.sh` checks against
`dist/public`.
