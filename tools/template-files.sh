# The files a generated project must hold, no more and no fewer (ecosystem plan §6.3).
# Sourced by tools/template-check.sh, which sets: client api pwa desktop mobile.
# A file added to the template belongs here too, or every set fails.
# A folder ending in `/` stands for everything in it.
# shellcheck disable=SC2154
expected_files() {
  printf '%s\n' .cargo/config.toml .config/nextest.toml .gitattributes .gitignore .node-version .nvmrc .template.toml \
    .githooks/commit-msg .githooks/pre-push .github/actions/web-tools/action.yml .github/dependabot.yml \
    .github/pull_request_template.md .github/workflows/{ci,release,restore-dev,static}.yml \
    AGENTS.md ARCHITECTURE.md CHANGELOG.md CLAUDE.md LICENSE README.md \
    Cargo.toml clippy.toml deny.toml leptosfmt.toml rust-toolchain.toml wrangler.toml \
    crates/app/Cargo.toml crates/app/src/lib.rs \
    crates/shared/Cargo.toml crates/shared/src/lib.rs \
    e2e/package.json e2e/package-lock.json e2e/playwright.config.ts e2e/tests/site.spec.ts \
    public/{_headers,favicon.svg,kit.css,site.css} \
    scripts/build.sh scripts/forbidden.txt \
    tools/{ci-steps,coverage,local-ci,merge,release,template-update,test-pre-push}.sh \
    tools/{deny-baseline.toml,repo.toml,tool-versions,wasm-clippy/clippy.toml}
  if [ "$client" = csr ]; then
    printf '%s\n' Trunk.toml crates/web/Cargo.toml crates/web/index.html crates/web/src/main.rs
  else
    echo crates/app/src/bin/render.rs
    [ "$client" = none ] || printf '%s\n' crates/web/Cargo.toml crates/web/src/lib.rs
  fi
  if [ "$api" = true ]; then
    printf '%s\n' crates/api/Cargo.toml crates/api/src/{lib,worker}.rs crates/api/tests/integration.rs
  fi
  if [ "$pwa" = true ]; then
    printf '%s\n' public/manifest.json public/pwa.js public/sw.js
  fi
  if [ "$desktop" = true ] || [ "$mobile" = true ]; then echo crates/native/; fi
  [ "$desktop" = false ] || printf '%s\n' scripts/build-desktop.{sh,ps1}
  [ "$mobile" = false ] || printf '%s\n' scripts/build-{android,ios}.{sh,ps1}
}
