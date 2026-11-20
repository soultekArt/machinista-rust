//! The `/manage` server side (tickets 0058/0059): sessions, the sign-in/out routes, content writes
//! and the media route. Preview-only review tooling lives in `preview`; this ships in prod.

pub mod auth;
pub mod content;
pub mod session;
pub mod setup;

/// The admin routes, merged into the server's router.
pub fn router() -> axum::Router {
    auth::router()
        .merge(content::router())
        .merge(setup::router())
}

/// The env is process-wide; route tests that change it take turns (auth, setup).
#[cfg(test)]
pub(crate) fn test_env_lock() -> &'static std::sync::Mutex<()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
}
