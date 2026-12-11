# This repo's checks. Sourced by tools/local-ci.sh, which explains `step`, `fresh`, `slow`,
# `skip`, `gap` and `missing`. GitHub Actions repeats them on `main` (.github/workflows).

template_e2e() {
  local status=0
  bash scripts/build-web.sh || return 1
  if [ -f wrangler.toml ]; then
    cp wrangler.toml "$LOG/wrangler.toml.orig"
    sed -i "s/{{project-name}}/e2e-check/" wrangler.toml
  fi
  (cd e2e && npm ci && npx playwright install chromium && npx playwright test) || status=1
  if [ -f wrangler.toml ]; then cp "$LOG/wrangler.toml.orig" wrangler.toml; fi
  return $status
}
# desktop.yml, mobile.yml and template.yml (project generation) are left to GitHub Actions on main.
# The version-bump check compares a release PR with main; GitHub Actions does it there.
fresh "licences and advisories" cargo deny --all-features check licenses advisories
step "fmt" cargo fmt --all -- --check
if command -v leptosfmt >/dev/null; then step "leptosfmt" leptosfmt --check crates; else missing "leptosfmt" leptosfmt; fi
no_big_files() {
  local f big=0
  while IFS= read -r -d '' f; do
    if [ -f "$f" ] && [ "$(wc -c <"$f")" -gt 2097152 ]; then echo "over 2 MB: $f"; big=1; fi
  done < <(git ls-files -z)
  return $big
}
step "no tracked file over 2 MB" no_big_files
step "clippy ssr" cargo clippy -p shared -p app -p ssg --all-targets --features app/ssr -- -D warnings
step "clippy hydrate wasm32" cargo clippy -p app -p web --target wasm32-unknown-unknown --features app/hydrate,web/hydrate -- -D warnings
if [ -f crates/api/Cargo.toml ]; then
  step "clippy api" cargo clippy -p api --all-targets -- -D warnings
  step "clippy api wasm32" cargo clippy -p api --target wasm32-unknown-unknown -- -D warnings
fi
slow step "docs" cargo doc --no-deps -p shared -p app --features app/ssr
step "tests" cargo nextest run --workspace --exclude desktop --features app/ssr --profile ci
if [ -n "${CHROMEDRIVER:-}" ]; then
  slow step "wasm browser tests" env CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER=wasm-bindgen-test-runner \
    WASM_BINDGEN_TEST_TIMEOUT=60 cargo test -p web --features hydrate --tests --target wasm32-unknown-unknown
else
  slow gap "wasm browser tests" "set CHROMEDRIVER to match your Chrome"
fi
if command -v cargo-leptos >/dev/null && command -v npx >/dev/null; then
  slow step "e2e" template_e2e
else
  slow missing "e2e" "cargo-leptos npx"
fi
