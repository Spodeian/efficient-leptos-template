# {{brand_name}}

A Leptos site on the Spodeian site kit, served at `{{domain}}`.

| Crate | Holds |
|---|---|
| `shared` | `SITE`: pages, navigation and API routes |
| `app` | The pages |
{% if client != "none" %}| `web` | {% if client == "islands" %}Hydrates the islands in the browser{% elsif client == "hydrate" %}Hydrates the pages in the browser{% else %}Runs the app in the browser{% endif %} |
{% endif %}{% if include_api %}| `api` | The Worker |
{% endif %}| `xtask` | Guard rules, build, check and deploy |
{% if include_desktop or include_mobile %}| `native` | The desktop and mobile app: the built site in a Tauri window |
{% endif %}
```bash
cargo xtask check
cargo xtask build --env preview
cargo xtask serve
```

`e2e/` browses the preview build; `bash tools/local-ci.sh` runs every check.

Replace every `<Draft>` with real copy before a production build.
{% if include_desktop or include_mobile %}
## The app

`scripts/build-{% if include_desktop %}desktop{% else %}android{% endif %}.sh` (or `.ps1`) builds it, after a production build of the
site. A `v*` tag builds every kind of release on GitHub. The app has no server of its own, so
anything that calls `/api` needs the deployed site's address.{% if include_mobile %}

The first Android or iOS build creates `crates/native/gen/`. Commit what you then edit there.{% endif %}
{% endif %}