# This repo's checks. Sourced by tools/local-ci.sh, which explains `step`, `fresh`, `slow`,
# `skip`, `gap` and `missing`. GitHub Actions repeats them on `main` (.github/workflows).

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
# `xtask check` lints each mode from the project's settings, which the template has yet to fill in.
if [ -f cargo-generate.toml ]; then
  step "clippy ssr" cargo clippy -p shared -p app -p xtask --all-targets --features app/ssr -- -D warnings
  step "clippy hydrate wasm32" cargo clippy -p app -p web --target wasm32-unknown-unknown --features app/hydrate,web/hydrate -- -D warnings
  step "clippy api" cargo clippy -p api --all-targets -- -D warnings
  step "clippy api wasm32" cargo clippy -p api --target wasm32-unknown-unknown -- -D warnings
else
  step "content checks and clippy" cargo xtask check
fi
slow step "docs" cargo doc --no-deps -p shared -p app --features app/ssr
test_pkgs=()
for p in api app shared web xtask; do
  if [ -d "crates/$p" ] && in_scope "$p"; then test_pkgs+=(-p "$p"); fi
done
if [ ${#test_pkgs[@]} -gt 0 ]; then
  _all_pkgs=("${PKGS[@]}")
  PKGS=("${test_pkgs[@]}")
  features=()
  ! in_scope app || features=(--features app/ssr)
  step "tests" run_tests --profile ci ${features[@]+"${features[@]}"}
  PKGS=("${_all_pkgs[@]}")
else
  skip "tests" "no crate in scope"
fi
# The template generates and checks a project per option set; a project checks itself.
site() {
  cargo xtask build --env preview --skip-check &&
    (cd e2e && npm ci --prefer-offline --no-audit --no-fund && npx playwright install chromium && npx playwright test)
}
# A project needs only the tools of what it was generated with; the template needs them all.
needs="wrangler npx"
if [ -f cargo-generate.toml ]; then
  run=(bash tools/template-check.sh)
  needs+=" cargo-generate cargo-leptos trunk wasm-bindgen worker-build"
else
  run=(site)
  [ ! -f crates/web/src/lib.rs ] || needs+=" cargo-leptos wasm-bindgen"
  [ ! -f Trunk.toml ] || needs+=" trunk"
  [ ! -d crates/api ] || needs+=" worker-build"
fi
have=1
for tool in $needs; do command -v "$tool" >/dev/null || have=0; done
if [ $have = 1 ]; then
  slow step "site build and e2e" "${run[@]}"
else
  slow missing "site build and e2e" "$needs"
fi
