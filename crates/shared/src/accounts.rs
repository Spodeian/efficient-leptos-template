//! The project has no visitor accounts.

use spodeian_site::manifest::Accounts;

/// What `SITE` says about accounts.
pub const ACCOUNTS: Option<Accounts> = None;

/// The site's page list, with any pages accounts need added.
macro_rules! pages {
    ($($page:expr),+ $(,)?) => {
        &[$($page),+]
    };
}
pub(crate) use pages;
