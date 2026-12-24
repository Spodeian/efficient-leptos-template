//! Visitor accounts: passkeys and emailed links, public profiles and their moderation.

#[cfg(target_arch = "wasm32")]
pub(crate) use mounted::mount;

#[cfg(target_arch = "wasm32")]
mod mounted {
    // no-cover-file: only runs inside a Worker; the kit tests what it wires.
    use std::rc::Rc;

    use shared::{ENQUIRY_FROM, SITE};
    use spodeian_site::server::{
        ApiMode, ByMode, CloudflareMailer, CloudflareTurnstile, D1Accounts, D1Moderation,
        D1Profiles, KvOutbox, Moderation, Passkeys, PreviewMailer, Profiles, R2Published, Router,
    };
    use worker::Env;

    /// Adds the account routes. Needs the `DB` and `PUBLISHED` bindings and the `ORIGIN`
    /// variable; while the API is off it adds nothing, so none of them is needed yet.
    pub(crate) fn mount(router: Router, env: &Env, mode: ApiMode) -> worker::Result<Router> {
        if mode == ApiMode::Off {
            return Ok(router);
        }
        let origin = env.var("ORIGIN")?.to_string();
        let brand = SITE.brand.name;
        let files = Rc::new(R2Published(env.bucket("PUBLISHED")?));
        let profiles = Profiles::new(
            D1Profiles(env.d1("DB")?),
            files.clone(),
            &origin,
            brand,
            include_str!("../profile.html"),
        );
        let turnstile = ByMode::pick(
            mode,
            || CloudflareTurnstile::live(env),
            || Some(CloudflareTurnstile::preview()),
        );
        let mut passkeys = Passkeys::new(&origin, brand, D1Accounts(env.d1("DB")?), turnstile)
            .map_err(|why| worker::Error::RustError(why.to_string()))?;
        // Emailed links need somewhere to send from: a preview without an `OUTBOX` has none.
        passkeys = match mode {
            ApiMode::Live => match env.send_email("EMAIL") {
                Ok(sender) => {
                    passkeys.email_links(ENQUIRY_FROM, "/sign-in", CloudflareMailer(sender))
                }
                Err(_) => passkeys,
            },
            _ => match env.kv("OUTBOX") {
                Ok(kv) => {
                    passkeys.email_links(ENQUIRY_FROM, "/sign-in", PreviewMailer(KvOutbox(kv)))
                }
                Err(_) => passkeys,
            },
        };
        let router = router.serve("/u/", files.clone()).serve("/data/", files);
        let (router, profiles) = profiles.mount(router);
        let (router, moderation) =
            Moderation::new(D1Moderation(env.d1("DB")?), profiles.clone()).mount(router);
        Ok(passkeys.holds(profiles).holds(moderation).mount(router))
    }
}

#[cfg(test)]
mod tests {
    use spodeian_site::server::ACCOUNTS_SCHEMA;

    /// `migrations/` is a copy of the kit's: a core upgrade that changes the tables fails here.
    #[test]
    fn migrations_match_the_kit() -> std::io::Result<()> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations");
        let mut files: Vec<_> = std::fs::read_dir(dir)?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<Result<_, _>>()?;
        files.sort();
        let mut all = String::new();
        for file in files {
            all.push_str(&std::fs::read_to_string(file)?);
        }
        assert_eq!(
            all.replace("\r\n", "\n"),
            ACCOUNTS_SCHEMA.replace("\r\n", "\n")
        );
        Ok(())
    }
}
