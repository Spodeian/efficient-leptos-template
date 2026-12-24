#!/usr/bin/env bash
# Generates a project for each set of options, then checks, tests, builds and browses it.
#   bash tools/template-check.sh                            every set below
#   bash tools/template-check.sh "islands true false true false false" ...   only these (the fields below)
# Needs cargo-generate, cargo-leptos, trunk, wasm-bindgen, worker-build, wrangler, cargo-deny and
# npm, and on Linux the WebKitGTK development packages for the sets with an app.
set -euo pipefail
shopt -s extglob
root=$(cd "$(dirname "$0")/.." && pwd)
# client include_api ecosystem include_pwa include_desktop include_mobile include_accounts
# egui_surfaces: every client with and without the Worker, include_pwa, include_desktop and
# include_mobile in pairs with it, accounts with every site client, and every surface choice.
sets=("islands true false true false false false none" "islands false true false true true false none"
  "hydrate true true true true false false none" "hydrate false false false false true false none"
  "none true false false true true false none" "none false false true false false false none"
  "csr true true false false true false none" "csr false false true true false false none"
  "islands false false true false false true both" "hydrate true false false false false true embedded"
  "none true false true false false true app" "csr true false false false false false app")
[ $# -eq 0 ] || sets=("$@")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# A copy of the tracked files only: cargo-generate would copy target/ too.
mkdir "$work/template"
(cd "$root" && git ls-files -z | xargs -0 tar -c) | tar -x -C "$work/template"
# One build folder for all the projects, so dependencies compile once.
export CARGO_TARGET_DIR=${TEMPLATE_CHECK_TARGET:-$root/target/template-check}

check() { # the eight fields above
  local name domain=my-site.example.com
  # Short: Cloudflare names, such as `<name>-published-preview`, stop at 63 characters.
  name=check-$(printf %s "$*" | cksum | cut -d' ' -f1)
  [ "$3" = false ] || domain=check.spodeian.trade
  # cargo-generate deletes hook files relative to the current folder, so run it from outside.
  (cd "$work" && cargo generate --path "$work/template" --name "$name" --silent --vcs none \
    -d brand_name="Check Studio" -d domain="$domain" -d forbidden_term="lorem ipsum" \
    -d client="$1" -d include_api="$2" -d ecosystem="$3" \
    -d include_pwa="$4" -d include_desktop="$5" -d include_mobile="$6" \
    -d include_accounts="$7" -d egui_surfaces="$8")
  cd "$work/$name"
  # (The Worker fills the fields of `profile.html` itself.)
  if grep -rnIE --exclude=profile.html '\{\{|\{%' Cargo.toml wrangler.toml rust-toolchain.toml crates public; then
    echo "template-check: unrendered template syntax" >&2
    return 1
  fi
  if [ -e options ] || [ -e generated.rhai ] || { [ "$2 $7" = "false false" ] && [ -e crates/api ]; } ||
    { [ "$1" = none ] && [ -e crates/web ]; } ||
    { [ "$4" = false ] && { [ -e public/pwa.js ] || [ -e public/manifest.json ]; }; } ||
    { [ "$5 $6" = "false false" ] && { [ -e crates/native ] || [ -e scripts ]; }; } ||
    { [ "$7" = false ] && { [ -e migrations ] || [ -e crates/api/profile.html ]; }; } ||
    { [ "$7" = true ] && { [ ! -e crates/api ] || [ ! -e migrations ]; }; } ||
    { [[ $8 != @(app|both) ]] && [ -e crates/egui-app ]; } ||
    { [[ $8 != @(embedded|both) ]] && [ -e crates/egui-example ]; }; then
    echo "template-check: files left behind" >&2
    return 1
  fi
  git init -q && git add -A && git -c user.name=check -c user.email=check@example.com commit -qm generated
  cargo xtask check
  cargo test --workspace -q
  cargo deny check advisories licenses
  cargo xtask build --env preview --skip-check
  (cd e2e && npm ci --prefer-offline --no-audit --no-fund && npx playwright install chromium && npx playwright test)
  # Production refuses drafts, so fill them in as an owner would.
  sed -i.bak -e 's/Draft, //' -e '/<\/\?Draft/d' crates/app/src/lib.rs && rm crates/app/src/lib.rs.bak
  git -c user.name=check -c user.email=check@example.com commit -qam filled
  cargo xtask build --env production
  # The service worker exists exactly when the project keeps working offline.
  if { [ "$4" = true ] && [ ! -e dist/public/sw.js ]; } || { [ "$4" = false ] && [ -e dist/public/sw.js ]; }; then
    echo "template-check: sw.js does not match include_pwa" >&2
    return 1
  fi
  cd "$root"
}

for set in "${sets[@]}"; do
  echo "=== template-check: $set"
  # shellcheck disable=SC2086
  check $set
done
