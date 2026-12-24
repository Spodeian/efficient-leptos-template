//! No visitor accounts: the router is served as it is.

#[cfg(target_arch = "wasm32")]
pub(crate) use unmounted::mount;

#[cfg(target_arch = "wasm32")]
mod unmounted {
    // no-cover-file: only runs inside a Worker.
    use spodeian_site::server::{ApiMode, Router};
    use worker::Env;

    /// Adds the account routes, when the project has accounts.
    // The accounts version of this cannot be `const`.
    #[allow(clippy::missing_const_for_fn)]
    pub(crate) fn mount(router: Router, _env: &Env, _mode: ApiMode) -> worker::Result<Router> {
        Ok(router)
    }
}
