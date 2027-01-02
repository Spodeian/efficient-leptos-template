# Architecture

`crates/shared` holds site metadata, route definitions, and shared API types. `crates/app`
draws the pages from them, and `scripts/build.sh` builds them with standard tools.
{% if client == "csr" %}The browser draws every page.{% elsif client == "none" %}Pages are built ahead of time and nothing runs in the browser.{% else %}Pages are built ahead of time; `crates/web` then hydrates {% if client == "islands" %}their islands{% else %}them{% endif %}.{% endif %}
{% if include_api %}
`crates/api` is the Worker behind `/api/*`. Everything else is served as static files.
{% endif %}{% if include_pwa %}
`public/sw.js` keeps a copy of what is visited, and `public/pwa.js` registers it, so visited pages work offline.
{% endif %}{% if include_desktop or include_mobile %}
`crates/native` is a Tauri window over the built site (`dist/public`). It has no server.
{% endif %}
Forbidden terms live in `scripts/forbidden.txt`, which `scripts/build.sh` checks against `dist/public`.
