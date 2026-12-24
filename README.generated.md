# {{brand_name}}

A Leptos site on the Spodeian site kit, served at `{{domain}}`.

| Crate | Holds |
|---|---|
| `shared` | `SITE`: pages, navigation and API routes |
| `app` | The pages |
{% if client != "none" %}| `web` | {% if client == "islands" %}Hydrates the islands in the browser{% elsif client == "hydrate" %}Hydrates the pages in the browser{% else %}Runs the app in the browser{% endif %} |
{% endif %}{% if include_api %}| `api` | The Worker |
{% endif %}{% if include_xtask %}| `xtask` | Guard rules, build, check and deploy |
{% endif %}{% if egui_surfaces == "app" or egui_surfaces == "both" %}| `egui-app` | The egui app at `/app/` |
{% endif %}{% if egui_surfaces == "embedded" or egui_surfaces == "both" %}| `egui-example` | The egui surface embedded in the home page |
{% endif %}{% if include_desktop or include_mobile %}| `native` | The desktop and mobile app: the built site in a Tauri window |
{% endif %}
{% if include_xtask %}```bash
cargo xtask check
cargo xtask build --env preview
cargo xtask serve
```{% else %}```bash
bash scripts/build.sh                 # preview build into dist/
wrangler dev --env preview            # serve it
bash scripts/build.sh production && wrangler deploy
```

The build needs{% if client == "csr" or egui_surfaces == "app" or egui_surfaces == "both" %} Trunk,{% endif %}{% if client == "islands" or client == "hydrate" or egui_surfaces == "embedded" or egui_surfaces == "both" %} `wasm-bindgen` (the version in `Cargo.lock`),{% endif %}{% if include_api %} `worker-build`,{% endif %} Wrangler and, for smaller `wasm`, binaryen's `wasm-opt`.
`scripts/forbidden.txt` lists terms that fail the build.{% endif %}

`e2e/` browses the preview build; `bash tools/local-ci.sh` runs every check.

Replace every `<Draft>` with real copy before a production build.

`bash tools/template-update.sh` brings in what has changed in the template since (needs
`cargo-generate`); review what it stages, then commit. Keep `.template.toml` committed.
{% if include_accounts %}
## Accounts

`migrations/` holds the D1 tables. Before the first deploy:

1. `wrangler d1 create` and `wrangler r2 bucket create` for each environment, then put the ids in `wrangler.toml`.
2. Make a Turnstile widget, put its site key in `crates/app/src/accounts.rs` and its secret in the Worker (`wrangler secret put TURNSTILE_SECRET`).
3. Set each environment's `ORIGIN` to the address it is served at: passkeys only work there.
4. Emailed links need a `send_email` binding named `EMAIL` in production.{% if include_xtask == false %}

Apply the migrations before each deploy that adds one, preview first. A push to `main` does the
production one itself.

```bash
wrangler d1 migrations apply DB --local --env preview     # for `wrangler dev`
bash scripts/build.sh preview && wrangler d1 migrations apply DB --remote --env preview && wrangler deploy --env preview
bash scripts/build.sh production && wrangler d1 migrations apply DB --remote && wrangler deploy
```{% endif %}

Public profiles are published at `/u/<name>` by `POST /api/v1/me/profile`; the kit has no form for it yet. The moderation routes under `/api/v1/admin/` take the `OUTBOX_TOKEN` secret as a bearer token.
{% endif %}{% if include_desktop or include_mobile %}
## The app

`scripts/build-{% if include_desktop %}desktop{% else %}android{% endif %}.sh` (or `.ps1`) builds it, after a production build of the
site. A `v*` tag builds every kind of release on GitHub. The app has no server of its own, so
anything that calls `/api` needs the deployed site's address.{% if include_mobile %}

The first Android or iOS build creates `crates/native/gen/`. Commit what you then edit there.{% endif %}
{% endif %}