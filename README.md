# efficient-leptos-template

A standalone `cargo generate` template for Leptos 0.8 websites and apps, with zero private dependencies.

Create a project with the command below, not GitHub's "Use this template" button. The button copies
the files as they are, with placeholders such as `{{project-name}}` unfilled and no options applied.

```bash
cargo generate --git https://github.com/Spodeian/efficient-leptos-template --name my-site
```

It asks for:

| Prompt | Choices |
|---|---|
| `brand_name`, `domain` | The business name and the domain, without `https://` |
| `forbidden_term` | A term that must never appear on the site |
| `client` | What runs in the browser. A site: `islands` (default), `hydrate` or `none`. An app: `csr` |
| `include_api` | The Cloudflare Worker behind `/api/*` (default yes) |
| `include_pwa` | A service worker, so the site works offline once visited and can be installed (default yes) |
| `include_desktop` | A Windows, macOS and Linux app: the built site in a Tauri window (default no) |
| `include_mobile` | The same for Android and iOS (default no) |

Then build and browse it:

```bash
bash scripts/dev.sh                  # local preview server
bash scripts/build.sh                # preview build into dist/public
wrangler dev --env preview           # serve it locally
```

Install the optional CLI tools quickly with `cargo-binstall`:

```bash
cargo binstall trunk wasm-bindgen-cli worker-build
```

Optional Cargo features (off by default to keep default builds fast and zero-toolchain):
- `parallel` (`crates/shared`): enables `rayon` for CPU-bound work on non-`wasm32` targets.
- `mimalloc` (`options/native`, when desktop/mobile is included): uses `mimalloc` as the global allocator on native targets.

Projects build with standard Rust and web tools: Trunk for browser-only (`csr`) apps,
`wasm-bindgen` and `crates/app/src/bin/render.rs` for pre-rendered sites, and Wrangler to deploy.
If `include_api = false`, `dist/public` is pure static HTML/CSS/WASM and can be deployed to any
static host (Cloudflare Pages, GitHub Pages, Netlify, or S3).

Each generated project has its own `LICENSE`. The template itself is under `LICENSE-MIT` or
`LICENSE-APACHE`, at your option. See [ARCHITECTURE.md](ARCHITECTURE.md) and
[TESTING.md](TESTING.md).

## Template updates

In a generated project, `bash tools/template-update.sh` brings in what has changed here since it was
made (needs git and `cargo-generate`). It reads the answers in `.template.toml`, merges the changes,
stages the result to review, and leaves conflict markers where the project and the template changed
the same lines. `--to <ref>` picks a version other than the default branch, `-d name=value` answers
a question added since, and `--from <commit>` names the starting commit when the project was edited
before its first commit.
