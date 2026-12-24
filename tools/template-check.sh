#!/usr/bin/env bash
# Generates a project for each set of options, then checks, tests, builds and browses it.
#   bash tools/template-check.sh                            every set below
#   bash tools/template-check.sh "islands true false true false false false none false" ...
#                                                           only these (the fields below)
#   bash tools/template-check.sh --files                    generation only, in seconds: each set's
#                                                           file list, and the refused combinations
# Needs cargo-generate; without --files also cargo-leptos, trunk, wasm-bindgen, worker-build,
# wrangler, cargo-deny and npm, and on Linux the WebKitGTK development packages for the sets with
# an app. Reads tracked files only: `git add` a new one first.
set -euo pipefail
shopt -s extglob
root=$(cd "$(dirname "$0")/.." && pwd)
# client include_api ecosystem include_pwa include_desktop include_mobile include_accounts
# egui_surfaces include_xtask
# Every value of each option appears with every value of each other one that it can go with
# (pairwise). Keep that when changing a set.
sets=(
  "none false false false false true false none true"
  "hydrate true true true true true false embedded false"
  "islands true false true false false true app false"
  "csr false true false true false false app true"
  "hydrate true true false false false false both true"
  "none false false true true true false both false"
  "islands true true true true true false none true"
  "none false true false false false true embedded true"
  "csr true false true false true false none false"
  "islands false false false true true false embedded false"
  "hydrate false false false false false true none false"
  "none true true false false true false app true"
  "hydrate false false true true true false app true"
  "islands false true true false false true both true"
)
# Combinations that cannot work, which generation must refuse.
refused=(
  "csr true false true false false true none false"
  "islands true false true true false true none false"
  "hydrate true false true false true true none false"
  "csr true false true false false false embedded false"
  "csr true false true false false false both false"
)
files_only=false
[ "${1:-}" != --files ] || { files_only=true; shift; }
[ $# -eq 0 ] || { sets=("$@"); refused=(); }
# shellcheck source=tools/template-files.sh
. "$root/tools/template-files.sh"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# A copy of the tracked files only: cargo-generate would copy target/ too.
mkdir "$work/template"
(cd "$root" && git ls-files -z | xargs -0 tar -c) | tar -x -C "$work/template"
# One build folder for all the projects, so dependencies compile once.
export CARGO_TARGET_DIR=${TEMPLATE_CHECK_TARGET:-$root/target/template-check}

generate() { # name, then the nine fields above
  local name=$1 domain=my-site.example.com
  shift
  [ "$3" = false ] || domain=check.spodeian.trade
  # cargo-generate deletes hook files relative to the current folder, so run it from outside.
  (cd "$work" && cargo generate --path "$work/template" --name "$name" --silent --vcs none \
    -d brand_name="Check Studio" -d domain="$domain" -d forbidden_term="lorem ipsum" \
    -d client="$1" -d include_api="$2" -d ecosystem="$3" \
    -d include_pwa="$4" -d include_desktop="$5" -d include_mobile="$6" \
    -d include_accounts="$7" -d egui_surfaces="$8" -d include_xtask="$9")
}

# The generated project holds exactly its files, filled in, and sends only /api to the Worker.
file_checks() { # the nine fields above
  local client=$1 api=$2 pwa=$4 desktop=$5 mobile=$6 accounts=$7 surfaces=$8 xtask=$9 routes
  [ "$accounts" = false ] || api=true
  if ! diff <(expected_files | LC_ALL=C sort) \
    <(find . -type f | sed -e 's|^\./||' -e 's|^\(crates/native/\).*|\1|' | LC_ALL=C sort -u); then
    echo "template-check: wrong files (< expected but missing, > not expected)" >&2
    return 1
  fi
  # (The Worker fills the fields of `profile.html` itself.)
  if grep -rnIE --exclude=profile.html '\{\{|\{%' Cargo.toml wrangler.toml rust-toolchain.toml crates public; then
    echo "template-check: unrendered template syntax" >&2
    return 1
  fi
  routes=$(sed -n '/^run_worker_first/,/^\]/s/^ *"\(.*\)",$/\1/p' wrangler.toml | tr '\n' ' ')
  local want=
  [ "$api" = false ] || want="/api/* "
  [ "$accounts" = false ] || want="/api/* /u/* /data/* "
  if [ "$routes" != "$want" ]; then
    echo "template-check: run_worker_first is '$routes', expected '$want'" >&2
    return 1
  fi
}

# The built output shows the chosen mode.
mode_check() { # client
  local ok=true page=dist/public/index.html
  case $1 in
    # The islands loader names `leptos-island`; a page need not hold one, as the kit has none.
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

# Each expected WebAssembly bundle was built, and none has outgrown tools/template-budgets.txt.
size_check() { # client
  local f key size base over=false found=" " want=()
  [ "$1" = none ] || want+=("$1")
  [ ! -d crates/api ] || { [ -d migrations ] && want+=(worker-accounts) || want+=(worker-api); }
  [ ! -d crates/egui-app ] || want+=(egui-app)
  [ ! -d crates/egui-example ] || want+=(egui-example)
  while IFS= read -r f; do
    case $f in
      dist/worker/*) key=worker-api; [ ! -d migrations ] || key=worker-accounts ;;
      */egui/example/*) key=egui-example ;;
      */egui-app-*) key=egui-app ;;
      *) key=$1 ;;
    esac
    found+="$key "
    size=$(gzip -9 -c "$f" | wc -c)
    base=$(awk -v k="$key" '$1 == k { print $2 }' "$root/tools/template-budgets.txt")
    echo "SIZE $key $size (budget from ${base:-nothing}) $f"
    if [ -z "$base" ] || [ $((size * 10)) -gt $((base * 11)) ]; then
      echo "template-check: $key is over its size budget" >&2
      over=true
    fi
  done < <(find dist -name '*.wasm' | LC_ALL=C sort)
  for key in ${want[@]+"${want[@]}"}; do
    if [[ $found != *" $key "* ]]; then
      echo "template-check: no $key bundle was built" >&2
      over=true
    fi
  done
  ! $over
}

check() { # the nine fields above
  local name
  # Short: Cloudflare names, such as `<name>-published-preview`, stop at 63 characters.
  name=check-$(printf %s "$*" | cksum | cut -d' ' -f1)
  generate "$name" "$@"
  cd "$work/$name"
  file_checks "$@"
  if $files_only; then
    cd "$root"
    return
  fi
  git init -q && git add -A && git -c user.name=check -c user.email=check@example.com commit -qm generated
  build() { # preview | production
    if [ -e scripts/build.sh ]; then bash scripts/build.sh "$1"; else cargo xtask build --env "$1" --skip-check; fi
  }
  if [ -e crates/xtask ]; then
    cargo xtask check
  else
    # The project's own lint and test steps, without tools/local-ci.sh around them.
    local mode=ssr
    [ "$1" != csr ] || mode=csr
    cargo fmt --all -- --check
    cargo clippy -p shared -p app --all-targets --features "app/$mode" -- -D warnings
  fi
  cargo test --workspace -q
  cargo deny check advisories licenses
  build preview
  (cd e2e && npm ci --prefer-offline --no-audit --no-fund && npx playwright install chromium && npx playwright test)
  # Production refuses drafts.
  if [ "$9" = false ] && build production; then
    echo "template-check: a production build accepted drafts" >&2
    return 1
  fi
  # Fill them in as an owner would.
  sed -i.bak -e 's/Draft, //' -e '/<\/\?Draft/d' crates/app/src/lib.rs && rm crates/app/src/lib.rs.bak
  git -c user.name=check -c user.email=check@example.com commit -qam filled
  build production
  mode_check "$1"
  size_check "$1"
  # The service worker exists exactly when the project keeps working offline.
  if { [ "$4" = true ] && [ ! -e dist/public/sw.js ]; } || { [ "$4" = false ] && [ -e dist/public/sw.js ]; }; then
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
    -d client=islands -d include_api=true -d ecosystem=false -d include_pwa=true \
    -d include_desktop=false -d include_mobile=false -d include_accounts=false \
    -d egui_surfaces=none -d include_xtask=false)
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
for set in ${refused[@]+"${refused[@]}"}; do
  echo "=== template-check, to be refused: $set"
  # shellcheck disable=SC2086
  if out=$(generate refused $set 2>&1); then
    echo "template-check: generation accepted a combination it must refuse" >&2
    exit 1
  elif ! grep -qE 'include_accounts|embedded egui surface' <<<"$out"; then
    printf '%s\ntemplate-check: refused for another reason\n' "$out" >&2
    exit 1
  fi
done
