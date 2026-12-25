# This repo's checks. Sourced by tools/local-ci.sh, which explains `step`, `fresh`, `slow`,
# `skip`, `gap` and `missing`. GitHub Actions repeats them on `main` (.github/workflows).

# The version-bump check compares a release PR with main; GitHub Actions does it there.
# The versions CI installs (tools/tool-versions). A different one here is only a note: this
# machine's tools are yours.
tool_versions() {
  local tool want have
  while read -r tool want; do
    command -v "$tool" >/dev/null || continue
    have=$("$tool" --version 2>/dev/null | head -n 1)
    grep -qwF "${want%$'\r'}" <<<"$have" || echo "note: CI uses $tool ${want%$'\r'}, this machine has: $have"
  done <tools/tool-versions
}
[ ! -f tools/tool-versions ] || tool_versions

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
elif [ -d crates/xtask ]; then
  step "content checks and clippy" cargo xtask check
else
  # Without xtask: the pages (or the app, for one drawn in the browser), then the Worker.
  mode=ssr
  [ ! -f Trunk.toml ] || mode=csr
  step "clippy app" cargo clippy -p shared -p app --all-targets --features app/$mode -- -D warnings
  if [ -f crates/web/src/lib.rs ]; then
    step "clippy hydrate wasm32" cargo clippy -p app -p web --target wasm32-unknown-unknown --features web/hydrate -- -D warnings
  elif [ -d crates/web ]; then
    step "clippy csr wasm32" cargo clippy -p app -p web --target wasm32-unknown-unknown -- -D warnings
  fi
  if [ -d crates/api ]; then
    step "clippy api" cargo clippy -p api --all-targets -- -D warnings
    step "clippy api wasm32" cargo clippy -p api --target wasm32-unknown-unknown -- -D warnings
  fi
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
# Seconds, so never skipped: every option set holds exactly its files (tools/template-files.sh).
if [ -f cargo-generate.toml ]; then
  if command -v cargo-generate >/dev/null; then
    step "template file sets" bash tools/template-check.sh --files
  else
    missing "template file sets" cargo-generate
  fi
fi
# The template generates and checks a project per option set; a project checks itself.
site() {
  if [ -f scripts/build.sh ]; then bash scripts/build.sh preview; else cargo xtask build --env preview --skip-check; fi &&
    (cd e2e && npm ci --prefer-offline --no-audit --no-fund && npx playwright install chromium && npx playwright test)
}
# A project needs only the tools of what it was generated with; the template needs them all.
needs="wrangler npx"
if [ -f cargo-generate.toml ]; then
  run=(bash tools/template-check.sh)
  needs+=" cargo-generate cargo-leptos trunk wasm-bindgen worker-build"
else
  run=(site)
  if [ -d crates/xtask ]; then
    [ ! -f crates/web/src/lib.rs ] || needs+=" cargo-leptos wasm-bindgen"
  else
    [ ! -f crates/web/src/lib.rs ] && [ ! -d crates/egui-example ] || needs+=" wasm-bindgen"
    [ ! -d crates/egui-app ] || needs+=" trunk"
  fi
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
