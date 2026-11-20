//! Sign-in and sign-out for `/manage` (ticket 0058). The PocketBase token stays in the session
//! store; the browser only ever sees an opaque session id in an HttpOnly cookie.

use std::time::Instant;

use axum::extract::Form;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::post;
use axum::Router;
use serde::Deserialize;

use super::session::{cleared_cookie, cookie_value, same_origin, session_id, store};

const MANAGE: &str = "/manage";
const COLLECTION: &str = "editors";

pub fn router() -> Router {
    Router::new()
        .route("/manage/sign-in", post(sign_in))
        .route("/manage/sign-out", post(sign_out))
}

/// Back to /manage, keeping the caller's frame query (the hidden `next` field) and an error.
pub(crate) fn manage_url(next: Option<&str>, error: Option<&str>) -> String {
    let mut url = next
        .filter(|next| next.starts_with("/manage") && !next.starts_with("//"))
        .unwrap_or(MANAGE)
        .to_string();
    if let Some(error) = error {
        url.push(if url.contains('?') { '&' } else { '?' });
        url.push_str("error=");
        url.push_str(error);
    }
    url
}

#[derive(Deserialize)]
pub struct SignIn {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub next: Option<String>,
}

#[derive(Deserialize)]
pub struct SignOut {
    #[serde(default)]
    pub next: Option<String>,
}

#[derive(Debug)]
pub enum AuthError {
    Rejected,
    Unavailable,
}

pub async fn sign_in(headers: HeaderMap, Form(form): Form<SignIn>) -> Response {
    if !same_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let next = form.next.as_deref();
    let email = form.email.trim();
    if email.is_empty() || form.password.is_empty() {
        return Redirect::to(&manage_url(next, Some("credentials"))).into_response();
    }
    match authenticate(email, &form.password).await {
        Ok(token) => {
            let created = store()
                .lock()
                .map(|mut store| store.create(Instant::now(), token, email.to_string()));
            let Ok(id) = created else {
                return Redirect::to(&manage_url(next, Some("unavailable"))).into_response();
            };
            let mut response = Redirect::to(&manage_url(next, None)).into_response();
            if let Ok(value) = cookie_value(&id).parse() {
                response.headers_mut().insert(header::SET_COOKIE, value);
            }
            response
        }
        Err(AuthError::Rejected) => {
            Redirect::to(&manage_url(next, Some("credentials"))).into_response()
        }
        Err(AuthError::Unavailable) => {
            Redirect::to(&manage_url(next, Some("unavailable"))).into_response()
        }
    }
}

pub async fn sign_out(headers: HeaderMap, Form(form): Form<SignOut>) -> Response {
    if !same_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let next = form.next.as_deref();
    if let Some(id) = session_id(&headers) {
        if let Ok(mut store) = store().lock() {
            store.remove(&id);
        }
    }
    let mut response = Redirect::to(&manage_url(next, None)).into_response();
    if let Ok(value) = cleared_cookie().parse() {
        response.headers_mut().insert(header::SET_COOKIE, value);
    }
    response
}

pub(crate) async fn authenticate(email: &str, password: &str) -> Result<String, AuthError> {
    let base =
        std::env::var("POCKETBASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8090".to_string());
    let response = reqwest::Client::new()
        .post(format!(
            "{base}/api/collections/{COLLECTION}/auth-with-password"
        ))
        .json(&serde_json::json!({ "identity": email, "password": password }))
        .send()
        .await
        .map_err(|_| AuthError::Unavailable)?;
    match response.status() {
        status if status.is_success() => {
            let body: serde_json::Value =
                response.json().await.map_err(|_| AuthError::Unavailable)?;
            body.get("token")
                .and_then(|token| token.as_str())
                .map(str::to_string)
                .ok_or(AuthError::Unavailable)
        }
        StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            Err(AuthError::Rejected)
        }
        _ => Err(AuthError::Unavailable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::post;
    use std::sync::Mutex;
    use tower::ServiceExt;

    /// The env is process-wide; the auth route tests take turns.
    fn env_lock() -> &'static Mutex<()> {
        crate::manage::test_env_lock()
    }

    /// A stand-in PocketBase that always answers `status` with `body`.
    async fn mock_pocketbase(status: u16, body: &'static str) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = Router::new().route(
            "/api/collections/editors/auth-with-password",
            post(move || async move {
                (
                    StatusCode::from_u16(status).unwrap(),
                    [(header::CONTENT_TYPE, "application/json")],
                    body,
                )
            }),
        );
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        format!("http://{address}")
    }

    async fn submit(uri: &str, body: &'static str, origin: Option<&'static str>) -> Response {
        let mut request = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::HOST, "127.0.0.1:3001")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        if let Some(origin) = origin {
            request = request.header(header::ORIGIN, origin);
        }
        router()
            .oneshot(request.body(Body::from(body)).unwrap())
            .await
            .unwrap()
    }

    #[test]
    fn a_wrong_password_redirects_without_a_cookie() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime.block_on(async {
            let base = mock_pocketbase(400, r#"{"message":"Failed to authenticate."}"#).await;
            std::env::set_var("POCKETBASE_URL", &base);
            let response = submit(
                "/manage/sign-in",
                "email=editor%40example.test&password=wrong",
                None,
            )
            .await;
            std::env::remove_var("POCKETBASE_URL");
            assert_eq!(response.status(), StatusCode::SEE_OTHER);
            assert_eq!(
                response.headers().get(header::LOCATION).unwrap(),
                "/manage?error=credentials"
            );
            assert!(response.headers().get(header::SET_COOKIE).is_none());
        });
    }

    #[test]
    fn a_right_password_sets_an_opaque_httponly_cookie() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime.block_on(async {
            let base = mock_pocketbase(200, r#"{"token":"pb-token-value"}"#).await;
            std::env::set_var("POCKETBASE_URL", &base);
            let response = submit(
                "/manage/sign-in",
                "email=editor%40example.test&password=right",
                None,
            )
            .await;
            std::env::remove_var("POCKETBASE_URL");
            assert_eq!(response.status(), StatusCode::SEE_OTHER);
            assert_eq!(response.headers().get(header::LOCATION).unwrap(), "/manage");
            let cookie = response
                .headers()
                .get(header::SET_COOKIE)
                .unwrap()
                .to_str()
                .unwrap()
                .to_string();
            assert!(cookie.contains("manage_session="), "{cookie}");
            assert!(cookie.contains("HttpOnly"), "{cookie}");
            assert!(cookie.contains("SameSite=Strict"), "{cookie}");
            assert!(!cookie.contains("pb-token-value"), "{cookie}");
        });
    }

    #[test]
    fn a_cross_origin_sign_in_is_forbidden() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime.block_on(async {
            let response = submit(
                "/manage/sign-in",
                "email=a%40b.test&password=x",
                Some("https://evil.example"),
            )
            .await;
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
        });
    }
}
