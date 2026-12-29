#!/usr/bin/env bash
# Generates a project for each set of options, then checks, tests, builds and browses it.
#   bash tools/template-check.sh                            every set below
#   bash tools/template-check.sh "islands true true false false" ...
#                                                           only these (the fields below)
#   bash tools/template-check.sh --files                    generation only, in seconds: each set's
#                                                           file list
# Needs cargo-generate; without --files also trunk, wasm-bindgen, worker-build, wrangler,
# cargo-deny and npm, and on Linux the WebKitGTK development packages for the sets with an app.
# Reads tracked files only: `git add` a new one first.
set -euo pipefail
shopt -s extglob
root=$(cd "$(dirname "$0")/.." && pwd)
# client include_api include_pwa include_desktop include_mobile
# Every value of each option appears with every value of each other one (pairwise).
sets=(
  "islands true true true true"
  "islands false false false false"
  "hydrate true false true false"
  "hydrate false true false true"
  "none true false false true"
  "none false true true false"
  "csr true true false false"
  "csr false false true true"
)
files_only=false
[ "${1:-}" != --files ] || { files_only=true; shift; }
[ $# -eq 0 ] || sets=("$@")
# shellcheck source=tools/template-files.sh
. "$root/tools/template-files.sh"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# A copy of the tracked files only: cargo-generate would copy target/ too.
mkdir "$work/template"
(cd "$root" && git ls-files -z | xargs -0 tar -c) | tar -x -C "$work/template"
# One build folder for all the projects, so dependencies compile once.
export CARGO_TARGET_DIR=${TEMPLATE_CHECK_TARGET:-$root/target/template-check}

generate() { # name, then the five fields above
  local name=$1
  shift
  # cargo-generate deletes hook files relative to the current folder, so run it from outside.
  (cd "$work" && cargo generate --path "$work/template" --name "$name" --silent --vcs none \
    -d brand_name="Check Studio" -d domain="my-site.example.com" -d forbidden_term="lorem ipsum" \
    -d client="$1" -d include_api="$2" -d include_pwa="$3" \
    -d include_desktop="$4" -d include_mobile="$5")
}

# The generated project holds exactly its files, filled in, and sends only /api to the Worker.
file_checks() { # the five fields above
  local client=$1 api=$2 pwa=$3 desktop=$4 mobile=$5 routes
  if ! diff <(expected_files | LC_ALL=C sort) \
    <(find . -type f | sed -e 's|^\./||' -e 's|^\(crates/native/\).*|\1|' | LC_ALL=C sort -u); then
    echo "template-check: wrong files (< expected but missing, > not expected)" >&2
    return 1
  fi
  if grep -rnIE '\{\{|\{%' Cargo.toml wrangler.toml rust-toolchain.toml crates public scripts; then
    echo "template-check: unrendered template syntax" >&2
    return 1
  fi
  routes=$(sed -n '/^run_worker_first/,/^\]/s/^ *"\(.*\)",$/\1/p' wrangler.toml | tr '\n' ' ')
  local want=
  [ "$api" = false ] || want="/api/* "
  if [ "$routes" != "$want" ]; then
    echo "template-check: run_worker_first is '$routes', expected '$want'" >&2
    return 1
  fi
}

# The built output shows the chosen mode.
mode_check() { # client
  local ok=true page=dist/public/index.html
  case $1 in
    islands) [ -d dist/public/pkg ] && grep -q 'leptos-island' $page || ok=false ;;
    hydrate) [ -d dist/public/pkg ] && ! grep -q 'leptos-island' $page || ok=false ;;
    none) [ ! -e dist/public/pkg ] || ok=false ;;
    csr) grep -q '\.wasm' $page || ok=false ;;
  esac
  if ! $ok; then
    echo "template-check: the built output does not show client = $1" >&2
    return 1
  fi
}

check() { # the five fields above
  local name
  # Short: Cloudflare names, such as `<name>-preview`, stop at 63 characters.
  name=check-$(printf %s "$*" | cksum | cut -d' ' -f1)
  generate "$name" "$@"
  cd "$work/$name"
  file_checks "$@"
  if $files_only; then
    cd "$root"
    return
  fi
  git init -q && git add -A && git -c user.name=check -c user.email=check@example.com commit -qm generated
  local mode=ssr
  [ "$1" != csr ] || mode=csr
  cargo fmt --all -- --check
  cargo clippy -p shared -p app --all-targets --features "app/$mode" -- -D warnings
  cargo test --workspace -q
  cargo deny check advisories licenses
  bash scripts/build.sh preview
  (cd e2e && npm ci --prefer-offline --no-audit --no-fund && npx playwright install chromium && npx playwright test)
  bash scripts/build.sh production
  mode_check "$1"
  # The service worker exists exactly when the project keeps working offline.
  if { [ "$3" = true ] && [ ! -e dist/public/sw.js ]; } || { [ "$3" = false ] && [ -e dist/public/sw.js ]; }; then
    echo "template-check: sw.js does not match include_pwa" >&2
    return 1
  fi
  cd "$root"
}

# A change to the template reaches a generated project that has its own edits, and a change to the
# same line as one of them is left as a conflict.
replay_check() {
  local template="$work/replay-template" name=replayed
  cp -r "$work/template" "$template"
  as_check() { git -c user.name=check -c user.email=check@example.com "$@"; }
  commit() { git add -A && as_check commit -qm "$1"; }
  (cd "$template" && git init -q && commit template)
  # A quote in the author's name must survive into the record and back.
  (cd "$work" && CARGO_NAME='Check "Q" O'\''Brien' cargo generate --path "$template" --name "$name" --silent --vcs none \
    -d brand_name="Check Studio" -d domain=my-site.example.com -d forbidden_term="lorem ipsum" \
    -d client=islands -d include_api=true -d include_pwa=true \
    -d include_desktop=false -d include_mobile=false)
  cd "$work/$name"
  git init -q && commit generated
  echo '/* ours */' >>public/site.css
  # The first update must read where to update from here, and keep it.
  sed -i.bak "s|^template = .*|template = \"$template\"|" .template.toml && rm .template.toml.bak
  commit ours
  echo 'dummy template change' >"$template/public/dummy.txt"
  sed -i.bak '1i /* theirs */' "$template/public/site.css" && rm "$template/public/site.css.bak"
  (cd "$template" && commit dummy)
  # No commit is recorded yet, so this also checks that the first update finds it.
  bash tools/template-update.sh
  grep -qF "template = \"$template\"" .template.toml
  grep -q 'theirs' public/site.css && grep -q 'ours' public/site.css && [ -f public/dummy.txt ]
  grep -qF "commit = \"$(git -C "$template" rev-parse HEAD)\"" .template.toml
  commit updated
  sed -i.bak 's/theirs/theirs, edited/' public/site.css && rm public/site.css.bak
  commit mine
  sed -i.bak 's/theirs/theirs, again/' "$template/public/site.css" && rm "$template/public/site.css.bak"
  (cd "$template" && commit again)
  if bash tools/template-update.sh --template "$template"; then
    echo "template-check: a conflicting template change was not reported" >&2
    return 1
  fi
  grep -q '^<<<<<<<' public/site.css
  cd "$root"
}

echo "=== template-check: replaying a template change"
replay_check

for set in "${sets[@]}"; do
  echo "=== template-check: $set"
  # shellcheck disable=SC2086
  check $set
done
