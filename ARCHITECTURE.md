# Architecture

A generated project is a small workspace on `spodeian-site`, which holds the build pipeline, the
page shell, preferences and the Worker's router.

| Crate | Holds | Left out when |
|---|---|---|
| `shared` | `SITE`: pages, navigation and API routes | never |
| `app` | The pages, one `App` component for every mode | never |
| `web` | Starts the browser bundle | `client = none` |
| `api` | The Worker | `include_api = false` |
| `xtask` | Guard rules, page rendering, build, check and deploy | never |

## How a project is made from this repo

The tree as committed is the `islands` + API variant, so it compiles here as it is.

- **Whole files** that differ by choice are in `options/`; `generated.rhai` moves the chosen ones into
  place, deletes what the choice leaves out, then deletes `options/`.
- **A few lines** that differ are inside Liquid tags written in comments (`Cargo.toml` files), or are
  Liquid inside a string (`wrangler.toml`, `xtask`).

Prefer a whole file to tags. `tools/template-check.sh` proves each set of options.

## Modes

| `client` | Pages | Browser bundle |
|---|---|---|
| `islands` | Pre-rendered | Hydrates `#[island]` components only |
| `hydrate` | Pre-rendered | Hydrates the whole page |
| `none` | Pre-rendered | None |
| `csr` | Drawn in the browser (`Render::Browser`) | The whole app, built by Trunk |

Guard rules live in `xtask`, not `SITE`: `SITE` is compiled into the browser bundle, which the guard
scans.
