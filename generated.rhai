// Turns the copied template into the chosen project. The template's own tree is the
// `islands` + API variant; `options/` holds what the other choices replace.

// The generated project gets its own licence, README and check settings, not the template's.
file::rename("LICENSE.generated", "LICENSE");
file::rename("README.generated.md", "README.md");
file::rename("tools/repo.generated.toml", "tools/repo.toml");

let client = variable::get("client");
if client == "hydrate" {
    file::rename("options/hydrate/web_lib.rs", "crates/web/src/lib.rs");
}
if client == "none" {
    file::delete("crates/web");
    file::rename("options/none/render.rs", "crates/xtask/src/render.rs");
}
if client == "csr" {
    file::delete("crates/web/src/lib.rs");
    file::rename("options/csr/main.rs", "crates/web/src/main.rs");
    file::rename("options/csr/index.html", "crates/web/index.html");
    file::rename("options/csr/web.Cargo.toml", "crates/web/Cargo.toml");
    file::rename("options/csr/Trunk.toml", "Trunk.toml");
    file::rename("options/csr/render.rs", "crates/xtask/src/render.rs");
}
if !variable::get("include_api") {
    file::delete("crates/api");
    file::rename("options/no-api/api.rs", "crates/shared/src/api.rs");
    file::rename("options/no-api/wrangler.toml", "wrangler.toml");
}
if variable::get("ecosystem") {
    file::rename("options/ecosystem/ecosystem.rs", "crates/shared/src/ecosystem.rs");
}
file::delete("options");
file::delete("generated.rhai");
