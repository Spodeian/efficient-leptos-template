# efficient-leptos-template

A `cargo generate` template for Leptos websites and apps on the Spodeian site kit.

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
| `include_accounts` | Passkey and emailed-link sign-in, public profiles and their moderation (default no; needs a site without `include_desktop` or `include_mobile`, and turns the API on) |
| `egui_surfaces` | `none` (default), an egui `app` at `/app/`, one `embedded` in the home page (needs a site), or `both` |
| `include_pwa` | A service worker, so the site works offline once visited and can be installed (default yes) |
| `include_desktop` | A Windows, macOS and Linux app: the built site in a Tauri window (default no) |
| `include_mobile` | The same for Android and iOS (default no) |
| `include_xtask` | Build with the kit's `xtask` (default no, see below) |
| `ecosystem` | Yes for a `*.spodeian.trade` project: shared preferences cookie and hub link |

Then build and browse it:

```bash
bash scripts/build.sh                # with include_xtask: cargo xtask build --env preview
wrangler dev --env preview           # with include_xtask: cargo xtask serve
```

By default a project builds with the standard tools: Trunk for what runs wholly in the browser,
`wasm-bindgen` and a small renderer for pre-rendered sites, and Wrangler to deploy.
`include_xtask` adds the kit's pipeline, which is needed for:

- a Content-Security-Policy that hashes inline scripts (without it, `'unsafe-inline'` is allowed);
- an offline cache of the whole site (without it, only visited pages are kept);
- content checks, broken-link and artifact scans, and the Worker size budget;
- `deploy` with migrations, smoke check and `rollback`, and `ci`, `seed`, `page`, `css` and
  `doctor` (so `public/kit.css` cannot be regenerated after a brand colour changes).

Replace every `<Draft>` in `crates/app` before a production build. Each generated project has its own
`LICENSE`. The template itself is under `LICENSE-MIT` or `LICENSE-APACHE`, at your option. See [ARCHITECTURE.md](ARCHITECTURE.md) and
[TESTING.md](TESTING.md).

## Template updates

In a generated project, `bash tools/template-update.sh` brings in what has changed here since it was
made (needs git and `cargo-generate`, with or without `include_xtask`). It reads the answers in
`.template.toml`, merges the changes, stages the result to review, and leaves conflict markers where
the project and the template changed the same lines. `--to <ref>` picks a version other than the
default branch, `-d name=value` answers a question added since, and `--from <commit>` names the
starting commit when the project was edited before its first commit.
