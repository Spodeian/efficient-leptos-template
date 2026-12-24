# Architecture

`crates/shared` holds `SITE`, the one description of pages, navigation and API routes. `crates/app`
draws the pages from it, and `crates/xtask` builds, checks and deploys them with `spodeian-site`.
{% if client == "csr" %}The browser draws every page.{% elsif client == "none" %}Pages are built ahead of time and nothing runs in the browser.{% else %}Pages are built ahead of time; `crates/web` then hydrates {% if client == "islands" %}their islands{% else %}them{% endif %}.{% endif %}
{% if include_api %}
`crates/api` is the Worker behind `/api/*`. Everything else is served as static files.
{% endif %}{% if include_pwa %}
The kit writes `sw.js`, and `public/pwa.js` registers it, so visited pages work offline.
{% endif %}{% if include_desktop or include_mobile %}
`crates/native` is a Tauri window over the built site (`dist/public`). It has no server.
{% endif %}
Guard rules live in `xtask`, not `SITE`: `SITE` is compiled into the browser bundle, which the guard
scans.
