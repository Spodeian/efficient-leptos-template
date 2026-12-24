# Architecture

A generated project is a small workspace on `spodeian-site`, which holds the build pipeline, the
page shell, preferences and the Worker's router.

| Crate | Holds | Left out when |
|---|---|---|
| `shared` | `SITE`: pages, navigation and API routes | never |
| `app` | The pages, one `App` component for every mode | never |
| `web` | Starts the browser bundle | `client = none` |
| `api` | The Worker | `include_api = false` |
| `native` | The desktop and mobile app: the built site in a Tauri window | neither `include_desktop` nor `include_mobile` |
| `xtask` | Guard rules, page rendering, build, check and deploy | `include_xtask = false` (the default) |

## How a project is made from this repo

The tree as committed is the `islands` + API variant, so it compiles here as it is.

- **Whole files** that differ by choice are in `options/`; `generated.rhai` moves the chosen ones into
  place, deletes what the choice leaves out, then deletes `options/`.
- **A few lines** that differ are inside Liquid tags written in comments (`Cargo.toml` and Rust
  files), or are Liquid inside a string (`wrangler.toml`, `xtask`).

Prefer a whole file to tags. `tools/template-check.sh` proves each set of options, and `tools/template-files.sh` lists the files a set may hold, so add a new file there too.

## With and without xtask

Without it, `scripts/build.sh` (from `options/no-xtask/`) runs Trunk, `wasm-bindgen`, `wasm-opt`
and `worker-build`; `crates/app/src/bin/render.rs` writes the pre-rendered pages and the sitemap.
The tree as committed keeps `xtask`, and `generated.rhai` removes it.

## Modes

| `client` | Pages | Browser bundle |
|---|---|---|
| `islands` | Pre-rendered | Hydrates `#[island]` components only |
| `hydrate` | Pre-rendered | Hydrates the whole page |
| `none` | Pre-rendered | None |
| `csr` | Drawn in the browser (`Render::Browser`) | The whole app, built by Trunk |

## The app and offline use

`native` bundles `dist/public`, the same files the site serves, so it needs no second build of the
pages. It has no server: anything that calls `/api` needs the deployed site's address. Its
`build.rs` creates `dist/public` so checks and tests compile before the first site build.

With `include_pwa`, the kit writes `sw.js` and `public/pwa.js` registers it (not inside the app).

Guard rules live in `xtask`, not `SITE`: `SITE` is compiled into the browser bundle, which the guard
scans.
