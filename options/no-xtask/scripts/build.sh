#!/usr/bin/env bash
# Builds the site into dist/ with the standard tools.
#   bash scripts/build.sh              preview: faster to build, kept out of search engines
#   bash scripts/build.sh production
set -euo pipefail
cd "$(dirname "$0")/.."
env=${1:-preview}
case $env in
  preview) profile=preview opt=-Os ;;
  production)
    profile=release opt=-Oz
    # `<Draft>` does not compile with this flag, so no placeholder copy goes live. Cargo adds
    # these per-target flags to the ones in .cargo/config.toml; RUSTFLAGS would replace them.
    if [ -n "${RUSTFLAGS:-}" ]; then
      export RUSTFLAGS="$RUSTFLAGS --cfg spodeian_production"
    else
      host=$(rustc -vV | sed -n 's/^host: //p' | tr 'a-z-' 'A-Z_')
      export "CARGO_TARGET_${host}_RUSTFLAGS=--cfg spodeian_production"
      export CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="--cfg spodeian_production"
    fi ;;
  *) echo "usage: build.sh [preview|production]" >&2; exit 2 ;;
esac
rm -rf dist
mkdir -p dist/public
target=$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')

# wasm-bindgen for one built crate: bundle <crate> <out-dir> <name>
bundle() {
  wasm-bindgen --target web --no-typescript --out-dir "$2" --out-name "$3" \
    "$target/wasm32-unknown-unknown/$profile/${1//-/_}.wasm"
  if command -v wasm-opt >/dev/null; then
    # Name what browsers run: `--all-features` lets a new binaryen rewrite imports into a form
    # they refuse to load. The same list as the Trunk pages' `data-wasm-opt-params`.
    wasm-opt "$opt" --enable-bulk-memory --enable-mutable-globals --enable-nontrapping-float-to-int \
      --enable-sign-ext --enable-reference-types --enable-multivalue -o "$2/$3_bg.wasm" "$2/$3_bg.wasm"
  else
    echo "build.sh: wasm-opt (binaryen) not found, so $3 is not size-optimised" >&2
  fi
}

# {% if client == "csr" %}
if [ "$env" = production ]; then trunk build --release; else trunk build --cargo-profile preview; fi
# {% else %}
cp -r public/. dist/public/
# Writes each page and the sitemap.
cargo run -q -p app --bin render --features ssr -- dist/public
# {% if client != "none" %}
cargo build -p web --profile "$profile" --target wasm32-unknown-unknown --features web/hydrate
bundle web dist/public/pkg web
# {% endif %}
# {% endif %}
# {% if egui_surfaces == "app" or egui_surfaces == "both" %}
trunk_flags=(--cargo-profile preview)
[ "$env" != production ] || trunk_flags=(--release)
(cd crates/egui-app && trunk build --public-url /app/ --dist ../../dist/public/app "${trunk_flags[@]}")
# {% endif %}
# {% if egui_surfaces == "embedded" or egui_surfaces == "both" %}
cargo build -p egui-example --profile "$profile" --target wasm32-unknown-unknown
bundle egui-example dist/public/egui/example example
# {% endif %}
# {% if include_api %}
(cd crates/api && worker-build --release --out-dir ../../dist/worker)
# {% endif %}

if [ "$env" = production ]; then
  printf 'User-agent: *\nAllow: /\n{% if client != "csr" %}Sitemap: https://{{domain}}/sitemap.xml\n{% endif %}' >dist/public/robots.txt
else
  printf 'User-agent: *\nDisallow: /\n' >dist/public/robots.txt
  printf '\n/*\n  X-Robots-Tag: noindex, nofollow\n' >>dist/public/_headers
fi
# The term that must never appear on the site.
if grep -riFf scripts/forbidden.txt dist/public; then
  echo "build.sh: a term from scripts/forbidden.txt is in the built site" >&2
  exit 1
fi
