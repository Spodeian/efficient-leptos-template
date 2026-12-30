# {{brand_name}}

A standalone Leptos 0.8 site served at `{{domain}}`.

| Crate | Holds |
|---|---|
| `shared` | Site metadata, routes, and shared API types |
| `app` | The pages and accessible shell |
{% if client != "none" %}| `web` | {% if client == "islands" %}Hydrates the islands in the browser{% elsif client == "hydrate" %}Hydrates the pages in the browser{% else %}Runs the app in the browser{% endif %} |
{% endif %}{% if include_api %}| `api` | The Cloudflare Worker behind `/api/*` |
{% endif %}{% if include_desktop or include_mobile %}| `native` | The desktop and mobile app: the built site in a Tauri window |
{% endif %}
```bash
bash scripts/dev.sh                   # local preview server
bash scripts/build.sh                 # preview build into dist/public
wrangler dev --env preview            # serve it
bash scripts/build.sh production && wrangler deploy
```

The build needs{% if client == "csr" %} Trunk,{% endif %}{% if client == "islands" or client == "hydrate" %} `wasm-bindgen` (the version in `Cargo.lock`),{% endif %}{% if include_api %} `worker-build`,{% endif %} Wrangler and, for smaller `wasm`, binaryen's `wasm-opt`.
Install the Rust CLI tools quickly with `cargo binstall trunk wasm-bindgen-cli worker-build`.
`scripts/forbidden.txt` lists terms that fail the build.

`e2e/` browses the preview build; run `cargo test --workspace` and `cargo clippy --workspace` locally.

`bash tools/template-update.sh` brings in what has changed in the template since (needs
`cargo-generate`); review what it stages, then commit. Keep `.template.toml` committed.
{% if include_desktop or include_mobile %}
## The app

`scripts/build-{% if include_desktop %}desktop{% else %}android{% endif %}.sh` (or `.ps1`) builds it, after a production build of the
site. A `v*` tag builds every kind of release on GitHub. The app has no server of its own, so
anything that calls `/api` needs the deployed site's address.{% if include_mobile %}

The first Android or iOS build creates `crates/native/gen/`. Commit what you then edit there.{% endif %}
{% endif %}
