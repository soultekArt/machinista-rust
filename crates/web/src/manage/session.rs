//! Editor sessions (ticket 0058): an in-memory id → PocketBase token store behind an HttpOnly
//! cookie scoped to `/manage` (ADR 0007).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::http::{header, HeaderMap};

pub const COOKIE_NAME: &str = "manage_session";
pub const SESSION_TTL: Duration = Duration::from_secs(8 * 60 * 60);

/// One signed-in editor. The token is PocketBase's; it never leaves the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub token: String,
    pub email: String,
    pub expires: Instant,
}

#[derive(Default)]
pub struct Store {
    sessions: HashMap<String, Session>,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    /// A new random id; the caller puts it in the cookie.
    pub fn create(&mut self, now: Instant, token: String, email: String) -> String {
        let id = uuid::Uuid::new_v4().simple().to_string();
        self.sessions.insert(
            id.clone(),
            Session {
                token,
                email,
                expires: now + SESSION_TTL,
            },
        );
        id
    }

    pub fn get(&mut self, now: Instant, id: &str) -> Option<Session> {
        match self.sessions.get(id) {
            Some(session) if session.expires > now => Some(session.clone()),
            Some(_) => {
                self.sessions.remove(id);
                None
            }
            None => None,
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.sessions.remove(id);
    }
}

static STORE: OnceLock<Mutex<Store>> = OnceLock::new();

pub fn store() -> &'static Mutex<Store> {
    STORE.get_or_init(|| Mutex::new(Store::new()))
}

/// `Secure` only in a prod build: the dev preview runs on plain http and would lose the cookie.
const SECURE: &str = if cfg!(feature = "preview") {
    ""
} else {
    "; Secure"
};

pub fn cookie_value(id: &str) -> String {
    format!(
        "{COOKIE_NAME}={id}; HttpOnly; SameSite=Strict; Path=/manage; Max-Age={}{SECURE}",
        SESSION_TTL.as_secs()
    )
}

pub fn cleared_cookie() -> String {
    format!("{COOKIE_NAME}=; HttpOnly; SameSite=Strict; Path=/manage; Max-Age=0{SECURE}")
}

/// The session id in the request's cookies, if any.
pub fn session_id(headers: &HeaderMap) -> Option<String> {
    let cookies = headers.get(header::COOKIE)?.to_str().ok()?;
    cookies.split(';').find_map(|part| {
        part.trim()
            .strip_prefix(&format!("{COOKIE_NAME}="))
            .map(str::to_string)
    })
}

/// The signed-in session for a request, if the cookie is live.
pub fn session(headers: &HeaderMap) -> Option<Session> {
    let id = session_id(headers)?;
    store().lock().ok()?.get(Instant::now(), &id)
}

/// A browser POST must come from this host. A request without Origin/Referer is not a browser
/// form post (a script or a test) and is allowed through.
pub fn same_origin(headers: &HeaderMap) -> bool {
    let Some(host) = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
    else {
        return true;
    };
    let Some(source) = headers
        .get(header::ORIGIN)
        .or_else(|| headers.get(header::REFERER))
        .and_then(|value| value.to_str().ok())
    else {
        return true;
    };
    source_host(source).is_some_and(|source| source == host)
}

fn source_host(source: &str) -> Option<&str> {
    let rest = source
        .strip_prefix("https://")
        .or_else(|| source.strip_prefix("http://"))?;
    Some(rest.split(['/', '?', '#']).next().unwrap_or(rest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderMap, HeaderValue};
    use std::time::{Duration, Instant};

    #[test]
    fn a_session_is_found_until_it_expires() {
        let mut store = Store::new();
        let t0 = Instant::now();
        let id = store.create(t0, "pb-token".into(), "editor@example.test".into());
        let session = store.get(t0 + Duration::from_secs(60), &id).expect("live");
        assert_eq!(session.token, "pb-token");
        assert!(store
            .get(t0 + SESSION_TTL + Duration::from_secs(1), &id)
            .is_none());
        assert!(store.get(t0, "nope").is_none());
    }

    #[test]
    fn the_cookie_is_httponly_strict_and_scoped_to_manage() {
        let cookie = cookie_value("abc");
        assert!(cookie.contains("manage_session=abc"), "{cookie}");
        assert!(cookie.contains("HttpOnly"), "{cookie}");
        assert!(cookie.contains("SameSite=Strict"), "{cookie}");
        assert!(cookie.contains("Path=/manage"), "{cookie}");
        assert!(cookie.contains("Max-Age="), "{cookie}");
        // The id is opaque; the PocketBase token never reaches the browser.
        assert!(!cookie.contains("pb-token"), "{cookie}");
    }

    #[test]
    fn a_cookie_header_yields_the_session_id() {
        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::COOKIE,
            HeaderValue::from_static("theme=dark; manage_session=abc123; other=1"),
        );
        assert_eq!(session_id(&headers), Some("abc123".into()));
        headers.remove(axum::http::header::COOKIE);
        assert_eq!(session_id(&headers), None);
    }

    #[test]
    fn a_cross_origin_post_is_refused() {
        let mut same = HeaderMap::new();
        same.insert(
            axum::http::header::HOST,
            HeaderValue::from_static("127.0.0.1:3001"),
        );
        same.insert(
            axum::http::header::ORIGIN,
            HeaderValue::from_static("http://127.0.0.1:3001"),
        );
        assert!(same_origin(&same));

        let mut cross = same.clone();
        cross.insert(
            axum::http::header::ORIGIN,
            HeaderValue::from_static("https://evil.example"),
        );
        assert!(!same_origin(&cross));

        // No Origin/Referer: not a browser form post, so the guard does not block it.
        let mut bare = HeaderMap::new();
        bare.insert(
            axum::http::header::HOST,
            HeaderValue::from_static("127.0.0.1:3001"),
        );
        assert!(same_origin(&bare));
    }
}
