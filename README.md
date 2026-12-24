# efficient-leptos-template

A `cargo generate` template for Leptos sites on the Spodeian site kit.

```bash
cargo generate --git https://github.com/Spodeian/efficient-leptos-template --name my-site
```

It asks for the business name, the domain and a term that must never appear on the site. Replace every
`<Draft>` in `crates/app` before a production build. Each generated project has its own `LICENSE`.
The template itself is under `LICENSE.md`.
