// Runs before the files are rendered: settles answers that depend on each other.
let client = variable::get("client");
if variable::get("include_accounts") {
    // The kit's sign-in components wire up pre-rendered pages only.
    if client == "csr" {
        throw "include_accounts needs a site: client = islands, hydrate or none";
    }
    // The app has no server of its own, so its relative `/api` calls would all fail.
    if variable::get("include_desktop") || variable::get("include_mobile") {
        throw "include_accounts cannot be used with include_desktop or include_mobile: the app has no server to sign in to";
    }
    variable::set("include_api", true);
}
let surfaces = variable::get("egui_surfaces");
// The kit's embedded surface loads with the page, so a browser-drawn app would never start it.
if client == "csr" && (surfaces == "embedded" || surfaces == "both") {
    throw "an embedded egui surface needs a site: client = islands, hydrate or none";
}
