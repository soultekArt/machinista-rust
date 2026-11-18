//! The `/manage` server side (tickets 0058/0059): sessions, the sign-in/out routes, content writes
//! and the media route. Preview-only review tooling lives in `preview`; this ships in prod.

pub mod auth;
pub mod content;
pub mod session;

/// The admin routes, merged into the server's router.
pub fn router() -> axum::Router {
    auth::router().merge(content::router())
}
