#!/usr/bin/env bash
# Starts a local preview server for development.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -f Trunk.toml ]; then
  exec trunk serve
else
  bash scripts/build.sh preview
  exec wrangler dev --env preview
fi
