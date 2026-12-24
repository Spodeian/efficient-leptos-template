# Testing

| Layer | Proves | Where | Run |
|---|---|---|---|
| Unit | Page lookup, and that every page renders | `crates/app`, `crates/xtask` | `cargo test --workspace` |
| End-to-end | The built site under `wrangler dev`: every page loads without errors, a site reads without JavaScript, the 404 page, WCAG 2 A/AA in all four themes, the outbox is protected | `e2e/` | see below |
| Template | Each set of options generates exactly its listed files, combinations that cannot work are refused, and each set checks, tests, passes `cargo deny`, keeps within its size budgets, builds for preview and production, and passes the end-to-end tests. It does not build app installers | `tools/template-check.sh` (template only) | `bash tools/template-check.sh` (`--files`: generation only, in seconds) |

```bash
cargo xtask build --env preview
cd e2e && npm ci && npx playwright install chromium && npx playwright test
```

`bash tools/local-ci.sh` runs everything before a merge; `--quick` leaves out the site build and
end-to-end tests.
