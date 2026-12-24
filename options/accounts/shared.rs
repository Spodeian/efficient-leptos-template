//! Visitor accounts: passkeys, with an emailed link as the fallback, and public profiles.

use spodeian_site::manifest::Accounts;

/// What `SITE` says about accounts.
pub const ACCOUNTS: Option<Accounts> = Some(Accounts {
    public_profiles: true,
    ..Accounts::DEFAULTS
});

/// The site's page list, with the sign-in page added.
macro_rules! pages {
    ($($page:expr),+ $(,)?) => {
        &[
            $($page,)+
            page(
                "sign-in",
                "/sign-in",
                "Sign in",
                "Sign in to {{brand_name}} with a passkey or an emailed link, or make an account.",
            )
            .nav(Nav::Hidden)
            .sitemap("0.3")
            .render(RENDER),
        ]
    };
}
pub(crate) use pages;
