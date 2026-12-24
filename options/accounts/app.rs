//! The kit's account menu and sign-in form.

use leptos::prelude::*;
use shared::SITE;
use spodeian_leptos_ui::site::{AccountMenu, SignIn};

/// Turnstile's public site key. Replace the test key with the site's own before going live:
/// the live Worker refuses the test key's tokens, so nobody could make an account.
const TURNSTILE_SITEKEY: &str = "1x00000000000000000000AA";

/// The account menu shown on every page.
pub(crate) fn menu() -> Option<AnyView> {
    Some(view! { <AccountMenu site=&SITE sign_in_href="/sign-in" /> }.into_any())
}

/// The body of a page accounts add.
pub(crate) fn body(id: &str) -> Option<AnyView> {
    (id == "sign-in").then(|| {
        view! {
            <SignIn site=&SITE>
                <div class="cf-turnstile" data-sitekey=TURNSTILE_SITEKEY></div>
                <script src="https://challenges.cloudflare.com/turnstile/v0/api.js" defer></script>
            </SignIn>
        }
        .into_any()
    })
}
