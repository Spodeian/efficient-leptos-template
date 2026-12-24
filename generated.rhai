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
    file::rename("options/none/render.rs", "crates/xtask/src/render.rs");
}
if client == "csr" {
    file::delete("crates/web/src/lib.rs");
    file::delete("crates/xtask/src/head.rs");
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
if variable::get("include_accounts") {
    // Each file replaces the template's no-accounts one of the same name.
    file::delete("crates/shared/src/accounts.rs");
    file::rename("options/accounts/shared.rs", "crates/shared/src/accounts.rs");
    file::delete("crates/shared/src/api.rs");
    file::rename("options/accounts/api_routes.rs", "crates/shared/src/api.rs");
    file::delete("crates/app/src/accounts.rs");
    file::rename("options/accounts/app.rs", "crates/app/src/accounts.rs");
    file::delete("crates/api/src/accounts.rs");
    file::rename("options/accounts/worker.rs", "crates/api/src/accounts.rs");
    file::rename("options/accounts/profile.html", "crates/api/profile.html");
    file::delete("crates/api/Cargo.toml");
    file::rename("options/accounts/api.Cargo.toml", "crates/api/Cargo.toml");
    file::rename("options/accounts/migrations", "migrations");
}
let surfaces = variable::get("egui_surfaces");
let egui_app = surfaces == "app" || surfaces == "both";
let egui_embedded = surfaces == "embedded" || surfaces == "both";
if egui_app || egui_embedded {
    file::delete("crates/shared/src/surfaces.rs");
    file::rename("options/egui/surfaces.rs", "crates/shared/src/surfaces.rs");
}
if egui_app {
    file::rename("options/egui/app", "crates/egui-app");
}
if egui_embedded {
    file::rename("options/egui/example", "crates/egui-example");
    file::delete("crates/app/src/surfaces.rs");
    file::rename("options/egui/embedded.rs", "crates/app/src/surfaces.rs");
}
if variable::get("ecosystem") {
    file::rename("options/ecosystem/ecosystem.rs", "crates/shared/src/ecosystem.rs");
}
if !variable::get("include_pwa") {
    file::delete("public/manifest.json");
    file::delete("public/pwa.js");
}
let desktop = variable::get("include_desktop");
let mobile = variable::get("include_mobile");
if desktop || mobile {
    file::rename("options/native", "crates/native");
}
if desktop || mobile {
    file::rename("options/scripts", "scripts");
    if !desktop {
        file::delete("scripts/build-desktop.sh");
        file::delete("scripts/build-desktop.ps1");
    }
    if !mobile {
        for name in ["build-android.sh", "build-android.ps1", "build-ios.sh", "build-ios.ps1"] {
            file::delete(`scripts/${name}`);
        }
    }
}
if !variable::get("include_xtask") {
    // Replaces the kit's build pipeline with a script over the standard tools.
    file::delete("crates/xtask");
    // `rename` makes no parent folders, so whole folders move; the app may have `scripts` already.
    if desktop || mobile {
        file::rename("options/no-xtask/scripts/build.sh", "scripts/build.sh");
        file::rename("options/no-xtask/scripts/forbidden.txt", "scripts/forbidden.txt");
    } else {
        file::rename("options/no-xtask/scripts", "scripts");
    }
    file::delete("public/_headers");
    file::rename("options/no-xtask/_headers", "public/_headers");
    if variable::get("include_pwa") {
        file::rename("options/no-xtask/sw.js", "public/sw.js");
    }
    if client != "csr" {
        file::rename("options/no-xtask/bin", "crates/app/src/bin");
    }
}
file::delete("options");
// cargo-generate before 0.26 leaves the pre-hook behind; newer ones may have removed it already.
try { file::delete("options.rhai"); } catch {}
file::delete("generated.rhai");
