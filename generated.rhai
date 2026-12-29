// Turns the copied template into the chosen project. The template's own tree is the
// `islands` + API variant; `options/` holds what the other choices replace.

// The generated project gets its own licence, README and check settings, not the template's.
file::rename("LICENSE.generated", "LICENSE");
file::rename("README.generated.md", "README.md");
file::rename("CHANGELOG.generated.md", "CHANGELOG.md");
file::rename("ARCHITECTURE.generated.md", "ARCHITECTURE.md");
file::rename("tools/repo.generated.toml", "tools/repo.toml");

let client = variable::get("client");
if client == "hydrate" {
    file::rename("options/hydrate/web_lib.rs", "crates/web/src/lib.rs");
}
if client == "none" {
    file::delete("crates/web");
}
if client == "csr" {
    file::delete("crates/web/src/lib.rs");
    file::delete("crates/app/src/bin");
    file::rename("options/csr/main.rs", "crates/web/src/main.rs");
    file::rename("options/csr/index.html", "crates/web/index.html");
    file::rename("options/csr/web.Cargo.toml", "crates/web/Cargo.toml");
    file::rename("options/csr/Trunk.toml", "Trunk.toml");
}
if !variable::get("include_api") {
    file::delete("crates/api");
    file::rename("options/no-api/wrangler.toml", "wrangler.toml");
}
if !variable::get("include_pwa") {
    file::delete("public/manifest.json");
    file::delete("public/pwa.js");
    file::delete("public/sw.js");
}
let desktop = variable::get("include_desktop");
let mobile = variable::get("include_mobile");
if desktop || mobile {
    file::rename("options/native", "crates/native");
    if desktop {
        file::rename("options/scripts/build-desktop.sh", "scripts/build-desktop.sh");
        file::rename("options/scripts/build-desktop.ps1", "scripts/build-desktop.ps1");
    }
    if mobile {
        for name in ["build-android.sh", "build-android.ps1", "build-ios.sh", "build-ios.ps1"] {
            file::rename(`options/scripts/${name}`, `scripts/${name}`);
        }
    }
}
file::delete("options");
file::delete("generated.rhai");
