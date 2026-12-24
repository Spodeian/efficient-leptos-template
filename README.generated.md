# {{brand_name}}

A Leptos site on the Spodeian site kit, served at `{{domain}}`.

| Crate | Holds |
|---|---|
| `shared` | `SITE`: pages, navigation and API routes |
| `app` | The pages |
| `web` | Hydrates the islands in the browser |
| `api` | The Worker |
| `xtask` | Guard rules, build, check and deploy |

```bash
cargo xtask check
cargo xtask build --env preview
cargo xtask serve
```

`e2e/` browses the preview build; `bash tools/local-ci.sh` runs every check.

Replace every `<Draft>` with real copy before a production build.
