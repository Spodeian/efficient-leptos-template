#!/usr/bin/env bash
# Generates a project for each set of options, then checks, tests, builds and browses it.
#   bash tools/template-check.sh                            every set below
#   bash tools/template-check.sh "islands true false" ...   only these (client include_api ecosystem)
# Needs cargo-generate, cargo-leptos, trunk, wasm-bindgen, worker-build, wrangler and npm.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
# Every client with and without the Worker; `ecosystem` varies alongside.
sets=("islands true false" "islands false true" "hydrate true true" "hydrate false false"
  "none true false" "none false false" "csr true true" "csr false false")
[ $# -eq 0 ] || sets=("$@")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# A copy of the tracked files only: cargo-generate would copy target/ too.
mkdir "$work/template"
(cd "$root" && git ls-files -z | xargs -0 tar -c) | tar -x -C "$work/template"
# One build folder for all the projects, so dependencies compile once.
export CARGO_TARGET_DIR=${TEMPLATE_CHECK_TARGET:-$root/target/template-check}

check() { # client include_api ecosystem
  local name=check-$1-$2-$3 domain=example.com
  [ "$3" = false ] || domain=check.spodeian.trade
  # cargo-generate deletes hook files relative to the current folder, so run it from outside.
  (cd "$work" && cargo generate --path "$work/template" --name "$name" --silent --vcs none \
    -d brand_name="Check Studio" -d domain="$domain" -d forbidden_term="lorem ipsum" \
    -d client="$1" -d include_api="$2" -d ecosystem="$3")
  cd "$work/$name"
  if grep -rnE '\{\{|\{%' Cargo.toml wrangler.toml crates public; then
    echo "template-check: unrendered template syntax" >&2
    return 1
  fi
  if [ -e options ] || [ -e generated.rhai ] || { [ "$2" = false ] && [ -e crates/api ]; } ||
    { [ "$1" = none ] && [ -e crates/web ]; }; then
    echo "template-check: files left behind" >&2
    return 1
  fi
  git init -q && git add -A && git -c user.name=check -c user.email=check@example.com commit -qm generated
  cargo xtask check
  cargo test --workspace -q
  cargo xtask build --env preview --skip-check
  (cd e2e && npm ci --prefer-offline --no-audit --no-fund && npx playwright install chromium && npx playwright test)
  # Production refuses drafts, so fill them in as an owner would.
  sed -i.bak -e 's/Draft, //' -e '/<\/\?Draft/d' crates/app/src/lib.rs && rm crates/app/src/lib.rs.bak
  git -c user.name=check -c user.email=check@example.com commit -qam filled
  cargo xtask build --env production
  cd "$root"
}

for set in "${sets[@]}"; do
  echo "=== template-check: $set"
  # shellcheck disable=SC2086
  check $set
done
