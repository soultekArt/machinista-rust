//! First-run editor setup (ticket 0070, ADR 0008): while the `editors` collection is empty,
//! `/manage` offers one account-creation form. The create happens server-side with the admin
//! token; the editor is signed in with the normal session.

use axum::extract::Form;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::Router;
use serde::Deserialize;

const COLLECTION: &str = "editors";

#[derive(Deserialize)]
pub struct Setup {
    pub email: String,
    pub password: String,
    pub confirm: String,
    #[serde(default)]
    pub next: Option<String>,
}

pub fn router() -> Router {
    Router::new().route("/manage/setup", post(setup))
}

fn base() -> String {
    std::env::var("POCKETBASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8090".to_string())
}

/// The server-held superuser token. It never reaches the browser and no route echoes it.
pub(crate) fn admin_token() -> Option<String> {
    std::env::var("POCKETBASE_ADMIN_TOKEN")
        .ok()
        .map(|token| token.trim().to_string())
        .filter(|token| !token.is_empty())
}

/// True while the `editors` collection has no record. `Err` is "cannot tell" (PocketBase down or
/// the token refused), which must never be read as "empty".
pub(crate) async fn editors_empty(token: &str) -> Result<bool, ()> {
    let response = reqwest::Client::new()
        .get(format!("{}/api/collections/{COLLECTION}/records", base()))
        .query(&[("perPage", "1"), ("skipTotal", "1")])
        .header(axum::http::header::AUTHORIZATION, token)
        .send()
        .await
        .map_err(|_| ())?;
    if !response.status().is_success() {
        return Err(());
    }
    let body: serde_json::Value = response.json().await.map_err(|_| ())?;
    Ok(body
        .get("items")
        .and_then(|items| items.as_array())
        .is_some_and(Vec::is_empty))
}

/// The card a server render starts with: the editor for a live session, otherwise setup while the
/// collection is empty, otherwise sign-in. Reading the session here is what keeps a signed-in
/// editor from seeing the sign-in card until hydration.
#[cfg(feature = "server")]
pub fn initial_view_for(
    headers: &HeaderMap,
    page: shared::site::Page,
) -> shared::content::ManageView {
    use shared::content::ManageView;

    if let Some(editor) = super::session::session(headers) {
        let content = crate::content::content_blocking(page);
        return ManageView::Editor {
            data: super::content::data_for(editor.email, page, &content),
        };
    }

    let Some(token) = admin_token() else {
        return ManageView::Login;
    };
    let url = format!(
        "{}/api/collections/{COLLECTION}/records?perPage=1&skipTotal=1",
        base()
    );
    let empty = ureq::get(&url)
        .set(axum::http::header::AUTHORIZATION.as_str(), &token)
        .call()
        .ok()
        .and_then(|response| response.into_json::<serde_json::Value>().ok())
        .and_then(|body| {
            body.get("items")
                .and_then(|items| items.as_array())
                .map(Vec::is_empty)
        });
    if empty == Some(true) {
        ManageView::Setup
    } else {
        ManageView::Login
    }
}

fn valid_email(email: &str) -> bool {
    email.len() <= 254
        && email.contains('@')
        && !email.chars().any(char::is_whitespace)
        && !email.starts_with('@')
        && !email.ends_with('@')
}

async fn create_editor(token: &str, email: &str, password: &str) -> Result<(), ()> {
    let response = reqwest::Client::new()
        .post(format!("{}/api/collections/{COLLECTION}/records", base()))
        .header(axum::http::header::AUTHORIZATION, token)
        .json(&serde_json::json!({
            "email": email,
            "password": password,
            "passwordConfirm": password,
        }))
        .send()
        .await
        .map_err(|_| ())?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(())
    }
}

pub async fn setup(headers: HeaderMap, Form(form): Form<Setup>) -> Response {
    use super::auth::{authenticate, manage_url};
    use super::session::{cookie_value, same_origin, store};
    use std::time::Instant;

    if !same_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let email = form.email.trim().to_string();
    if !valid_email(&email) || form.password.chars().count() < 8 || form.password != form.confirm {
        return axum::response::Redirect::to(&manage_url(form.next.as_deref(), Some("setup")))
            .into_response();
    }
    let Some(token) = admin_token() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    match editors_empty(&token).await {
        Ok(true) => {}
        Ok(false) => return StatusCode::CONFLICT.into_response(),
        Err(()) => return StatusCode::BAD_GATEWAY.into_response(),
    }
    if create_editor(&token, &email, &form.password).await.is_err() {
        // A lost race shows up here as PocketBase's duplicate refusal; say so plainly.
        return match editors_empty(&token).await {
            Ok(false) => StatusCode::CONFLICT.into_response(),
            _ => StatusCode::BAD_GATEWAY.into_response(),
        };
    }
    match authenticate(&email, &form.password).await {
        Ok(pb_token) => {
            let id = store()
                .lock()
                .map(|mut store| store.create(Instant::now(), pb_token, email));
            let Ok(id) = id else {
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            };
            let mut response =
                axum::response::Redirect::to(&manage_url(form.next.as_deref(), None))
                    .into_response();
            if let Ok(value) = cookie_value(&id).parse() {
                response
                    .headers_mut()
                    .insert(axum::http::header::SET_COOKIE, value);
            }
            response
        }
        Err(_) => {
            axum::response::Redirect::to(&manage_url(form.next.as_deref(), Some("unavailable")))
                .into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{header, Request};
    use axum::routing::get;
    use axum::{Json, Router};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    /// The env is process-wide; auth and setup route tests take turns.
    fn env_lock() -> &'static Mutex<()> {
        crate::manage::test_env_lock()
    }

    struct PocketBase {
        empty: bool,
        creates: AtomicUsize,
        auth_headers: Mutex<Vec<String>>,
        created: Mutex<Vec<serde_json::Value>>,
    }

    async fn list(
        axum::extract::State(pb): axum::extract::State<Arc<PocketBase>>,
        headers: HeaderMap,
    ) -> Json<serde_json::Value> {
        pb.auth_headers.lock().unwrap().push(
            headers
                .get(header::AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default()
                .to_string(),
        );
        let items = if pb.empty {
            serde_json::json!([])
        } else {
            serde_json::json!([{ "id": "editor-one" }])
        };
        Json(serde_json::json!({ "items": items }))
    }

    async fn create(
        axum::extract::State(pb): axum::extract::State<Arc<PocketBase>>,
        Json(body): Json<serde_json::Value>,
    ) -> Json<serde_json::Value> {
        pb.creates.fetch_add(1, Ordering::SeqCst);
        pb.created.lock().unwrap().push(body);
        Json(serde_json::json!({ "id": "editor-new" }))
    }

    async fn authenticate() -> Json<serde_json::Value> {
        Json(serde_json::json!({ "token": "pb-editor-token" }))
    }

    async fn mock(empty: bool) -> (String, Arc<PocketBase>) {
        let pb = Arc::new(PocketBase {
            empty,
            creates: AtomicUsize::new(0),
            auth_headers: Mutex::new(Vec::new()),
            created: Mutex::new(Vec::new()),
        });
        let app = Router::new()
            .route("/api/collections/editors/records", get(list).post(create))
            .route(
                "/api/collections/editors/auth-with-password",
                axum::routing::post(authenticate),
            )
            .with_state(pb.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{address}"), pb)
    }

    async fn submit(body: &'static str, origin: Option<&'static str>) -> Response {
        let mut request = Request::builder()
            .method("POST")
            .uri("/manage/setup")
            .header(header::HOST, "127.0.0.1:3001")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        if let Some(origin) = origin {
            request = request.header(header::ORIGIN, origin);
        }
        crate::manage::router()
            .oneshot(request.body(Body::from(body)).unwrap())
            .await
            .unwrap()
    }

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    const VALID: &str = "email=editor%40example.test&password=longenough&confirm=longenough";

    #[test]
    fn a_full_setup_creates_one_account_and_signs_in() {
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime().block_on(async {
            let (base, pb) = mock(true).await;
            std::env::set_var("POCKETBASE_URL", &base);
            std::env::set_var("POCKETBASE_ADMIN_TOKEN", "admin-token");
            let response = submit(VALID, None).await;
            std::env::remove_var("POCKETBASE_URL");
            std::env::remove_var("POCKETBASE_ADMIN_TOKEN");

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
            assert!(!cookie.contains("pb-editor-token"), "{cookie}");
            assert_eq!(pb.creates.load(Ordering::SeqCst), 1);
            assert_eq!(
                pb.auth_headers.lock().unwrap().first().unwrap(),
                "admin-token"
            );
            let created = pb.created.lock().unwrap();
            assert_eq!(created[0]["email"], "editor@example.test");
            assert_eq!(created[0]["passwordConfirm"], "longenough");
        });
    }

    #[test]
    fn a_second_setup_is_refused_once_an_account_exists() {
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime().block_on(async {
            let (base, pb) = mock(false).await;
            std::env::set_var("POCKETBASE_URL", &base);
            std::env::set_var("POCKETBASE_ADMIN_TOKEN", "admin-token");
            let response = submit(VALID, None).await;
            std::env::remove_var("POCKETBASE_URL");
            std::env::remove_var("POCKETBASE_ADMIN_TOKEN");

            assert_eq!(response.status(), StatusCode::CONFLICT);
            assert_eq!(pb.creates.load(Ordering::SeqCst), 0);
        });
    }

    #[test]
    fn a_live_session_renders_the_editor_on_the_server() {
        use crate::manage::session;
        use axum::http::header::{HeaderValue, COOKIE};
        use std::time::Instant;

        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        std::env::set_var("POCKETBASE_URL", "http://127.0.0.1:9");
        let id = session::store().lock().unwrap().create(
            Instant::now(),
            "pb-token".into(),
            "editor@example.test".into(),
        );
        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            HeaderValue::from_str(&format!("manage_session={id}")).unwrap(),
        );
        let view = initial_view_for(&headers, shared::site::DEFAULT_PAGE);
        session::store().lock().unwrap().remove(&id);
        std::env::remove_var("POCKETBASE_URL");

        match view {
            shared::content::ManageView::Editor { data } => {
                assert_eq!(data.email, "editor@example.test");
                assert_eq!(data.values.len(), shared::site::FIELDS.len());
            }
            other => panic!("expected the editor, got {other:?}"),
        }
    }

    #[test]
    fn a_short_password_redirects_without_creating() {
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime().block_on(async {
            let response = submit(
                "email=editor%40example.test&password=short&confirm=short",
                None,
            )
            .await;
            assert_eq!(response.status(), StatusCode::SEE_OTHER);
            assert_eq!(
                response.headers().get(header::LOCATION).unwrap(),
                "/manage?error=setup"
            );
        });
    }

    #[test]
    fn a_mismatched_confirm_redirects_without_creating() {
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime().block_on(async {
            let response = submit(
                "email=editor%40example.test&password=longenough&confirm=different",
                None,
            )
            .await;
            assert_eq!(response.status(), StatusCode::SEE_OTHER);
            assert_eq!(
                response.headers().get(header::LOCATION).unwrap(),
                "/manage?error=setup"
            );
        });
    }

    #[test]
    fn a_bad_email_redirects_without_creating() {
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime().block_on(async {
            let response = submit(
                "email=not-an-address&password=longenough&confirm=longenough",
                None,
            )
            .await;
            assert_eq!(response.status(), StatusCode::SEE_OTHER);
            assert_eq!(
                response.headers().get(header::LOCATION).unwrap(),
                "/manage?error=setup"
            );
        });
    }

    #[test]
    fn a_cross_origin_setup_is_forbidden() {
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime().block_on(async {
            let response = submit(VALID, Some("https://evil.example")).await;
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
        });
    }

    #[test]
    fn setup_without_an_admin_token_is_unavailable() {
        let _guard = env_lock().lock().unwrap_or_else(|err| err.into_inner());
        runtime().block_on(async {
            std::env::remove_var("POCKETBASE_ADMIN_TOKEN");
            let response = submit(VALID, None).await;
            assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        });
    }
}
