# {{brand_name}}

A Leptos site on the Spodeian site kit, served at `{{domain}}`.

| Crate | Holds |
|---|---|
| `shared` | `SITE`: pages, navigation, API routes and guard rules |
| `app` | The pages |
| `web` | Hydrates the islands in the browser |
| `api` | The Worker |
| `xtask` | Build, check and deploy |

```bash
cargo xtask check
cargo xtask build --env preview
cargo xtask serve
```

Replace every `<Draft>` with real copy before a production build.
