//! The content write API, uploads and the media route (ticket 0059). Every write needs the editor
//! session and a same-origin request; the editor's PocketBase token does the actual write, so the
//! browser never holds a credential.

use std::collections::HashMap;

use axum::extract::{Multipart, Path};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

use super::session;
use crate::content as read;

const COLLECTION: &str = "page_content";
const MAX_UPLOAD: usize = 5 * 1024 * 1024;

pub fn router() -> Router {
    Router::new()
        .route("/manage/state", get(state))
        .route("/manage/content", post(save))
        .route("/manage/content/reset", post(reset))
        .route("/manage/media", post(upload))
        .route("/content/media/{page}/{key}", get(media))
}

/// What `/manage` shows: the editor for a live session, else setup while `editors` is empty,
/// else the sign-in card. The page's server render starts from the same answer (0070).
async fn state(headers: HeaderMap) -> Response {
    use shared::content::ManageView;

    let Some(editor) = session::session(&headers) else {
        let view = match super::setup::admin_token() {
            Some(token) => match super::setup::editors_empty(&token).await {
                Ok(true) => ManageView::Setup,
                _ => ManageView::Login,
            },
            None => ManageView::Login,
        };
        return Json(view).into_response();
    };
    let content = read::content(shared::content::Page::Home).await;
    let mut values = HashMap::new();
    let mut saved = Vec::new();
    for field in shared::content::fields(shared::content::Page::Home) {
        let value = if field.kind.is_image() {
            content.image(field.key)
        } else {
            content.text(field.key)
        };
        if !content.is_default(field.key) {
            saved.push(field.key.to_string());
        }
        values.insert(field.key.to_string(), value.to_string());
    }
    Json(ManageView::Editor {
        data: shared::content::ManageData {
            email: editor.email,
            values,
            saved,
        },
    })
    .into_response()
}

#[derive(Deserialize)]
struct Save {
    page: String,
    values: HashMap<String, String>,
}

#[derive(Deserialize)]
struct Reset {
    page: String,
    key: String,
}

fn page_from_key(key: &str) -> Option<shared::content::Page> {
    shared::content::Page::from_key(key)
}

/// The registry's rule for one value; `Err` is the reason (never the raw input).
pub(crate) fn validate(key: &str, value: &str) -> Result<String, String> {
    let field = shared::content::field(key).ok_or("unknown field")?;
    if field.kind.is_image() {
        return Err("image fields are uploaded".to_string());
    }
    let value = value.trim();
    if value.is_empty() {
        return Err("empty value".to_string());
    }
    if value.chars().count() > field.max {
        return Err("too long".to_string());
    }
    match field.kind {
        shared::content::FieldKind::Url => {
            if !(value.starts_with("http://") || value.starts_with("https://")) {
                return Err("not an http(s) url".to_string());
            }
        }
        shared::content::FieldKind::Email => {
            if !value.contains('@') || value.len() > 254 {
                return Err("not an email address".to_string());
            }
        }
        shared::content::FieldKind::Image => {}
        shared::content::FieldKind::Text | shared::content::FieldKind::Multiline => {}
    }
    if key == "card.video_id"
        && !(value.len() == 11
            && value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'))
    {
        return Err("not a video id".to_string());
    }
    Ok(value.to_string())
}

fn base() -> String {
    std::env::var("POCKETBASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8090".to_string())
}

fn client() -> reqwest::Client {
    reqwest::Client::new()
}

pub(crate) async fn find_row(
    token: &str,
    page: &str,
    key: &str,
) -> Result<Option<(String, String)>, ()> {
    let response = client()
        .get(format!("{}/api/collections/{COLLECTION}/records", base()))
        .query(&[
            ("filter", format!("page='{page}'&&key='{key}'")),
            ("perPage", "1".to_string()),
            ("skipTotal", "1".to_string()),
        ])
        .header(header::AUTHORIZATION, token)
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
        .and_then(|items| items.first())
        .and_then(|item| {
            Some((
                item.get("id")?.as_str()?.to_string(),
                item.get("asset")
                    .and_then(|asset| asset.as_str())
                    .unwrap_or_default()
                    .to_string(),
            ))
        }))
}

/// Create or update the row for one field, with the editor's token.
pub(crate) async fn upsert(token: &str, page: &str, key: &str, value: &str) -> Result<(), ()> {
    let response = match find_row(token, page, key).await? {
        Some((id, _)) => {
            client()
                .patch(format!(
                    "{}/api/collections/{COLLECTION}/records/{id}",
                    base()
                ))
                .json(&serde_json::json!({ "value": value }))
                .header(header::AUTHORIZATION, token)
                .send()
                .await
        }
        None => {
            client()
                .post(format!("{}/api/collections/{COLLECTION}/records", base()))
                .json(&serde_json::json!({ "page": page, "key": key, "value": value }))
                .header(header::AUTHORIZATION, token)
                .send()
                .await
        }
    }
    .map_err(|_| ())?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(())
    }
}

mod save_route {

    use super::*;

    pub async fn save(headers: HeaderMap, Json(body): Json<Save>) -> Response {
        if !session::same_origin(&headers) {
            return StatusCode::FORBIDDEN.into_response();
        }
        let Some(editor) = session::session(&headers) else {
            return StatusCode::UNAUTHORIZED.into_response();
        };
        let Some(page) = page_from_key(&body.page) else {
            return StatusCode::UNPROCESSABLE_ENTITY.into_response();
        };
        if body.values.is_empty() {
            return (StatusCode::UNPROCESSABLE_ENTITY, "no values").into_response();
        }
        let mut clean = Vec::new();
        for (key, value) in &body.values {
            match validate(key, value) {
                Ok(value) => clean.push((key.clone(), value)),
                Err(reason) => {
                    return (StatusCode::UNPROCESSABLE_ENTITY, reason).into_response();
                }
            }
        }
        for (key, value) in clean {
            if upsert(&editor.token, page.key(), &key, &value)
                .await
                .is_err()
            {
                return (StatusCode::BAD_GATEWAY, "content store unavailable").into_response();
            }
        }
        read::invalidate().await;
        Json(serde_json::json!({ "saved": body.values.keys().collect::<Vec<_>>() })).into_response()
    }

    pub async fn reset(headers: HeaderMap, Json(body): Json<Reset>) -> Response {
        if !session::same_origin(&headers) {
            return StatusCode::FORBIDDEN.into_response();
        }
        let Some(editor) = session::session(&headers) else {
            return StatusCode::UNAUTHORIZED.into_response();
        };
        let Some(page) = page_from_key(&body.page) else {
            return StatusCode::UNPROCESSABLE_ENTITY.into_response();
        };
        if shared::content::field(&body.key).is_none() {
            return (StatusCode::UNPROCESSABLE_ENTITY, "unknown field").into_response();
        }
        let Ok(Some((id, _))) = find_row(&editor.token, page.key(), &body.key).await else {
            // Nothing saved: the field already renders its default.
            read::invalidate().await;
            return Json(serde_json::json!({ "reset": body.key })).into_response();
        };
        let response = client()
            .delete(format!(
                "{}/api/collections/{COLLECTION}/records/{id}",
                base()
            ))
            .header(header::AUTHORIZATION, &editor.token)
            .send()
            .await;
        if !matches!(response, Ok(ref response) if response.status().is_success()) {
            return (StatusCode::BAD_GATEWAY, "content store unavailable").into_response();
        }
        read::invalidate().await;
        Json(serde_json::json!({ "reset": body.key })).into_response()
    }
}

use save_route::{reset, save};

async fn upload(headers: HeaderMap, mut multipart: Multipart) -> Response {
    if !session::same_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Some(editor) = session::session(&headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let mut page = String::new();
    let mut key = String::new();
    let mut file: Option<(String, Vec<u8>)> = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "page" => page = field.text().await.unwrap_or_default(),
            "key" => key = field.text().await.unwrap_or_default(),
            "file" => {
                let content_type = field.content_type().unwrap_or_default().to_string();
                let bytes = field.bytes().await.unwrap_or_default().to_vec();
                file = Some((content_type, bytes));
            }
            _ => {}
        }
    }
    let Some(page) = page_from_key(&page) else {
        return StatusCode::UNPROCESSABLE_ENTITY.into_response();
    };
    let Some(definition) = shared::content::field(&key) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "unknown field").into_response();
    };
    if !definition.kind.is_image() {
        return (StatusCode::UNPROCESSABLE_ENTITY, "not an image field").into_response();
    }
    let Some((content_type, bytes)) = file else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "no file").into_response();
    };
    if !matches!(
        content_type.as_str(),
        "image/png" | "image/jpeg" | "image/webp"
    ) {
        return (StatusCode::UNPROCESSABLE_ENTITY, "png, jpeg or webp only").into_response();
    }
    if bytes.is_empty() || bytes.len() > MAX_UPLOAD {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            "file is empty or over 5 MB",
        )
            .into_response();
    }
    let extension = match content_type.as_str() {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        _ => "webp",
    };
    let part = match reqwest::multipart::Part::bytes(bytes)
        .file_name(format!("{}.{}", key.replace('.', "-"), extension))
        .mime_str(&content_type)
    {
        Ok(part) => part,
        Err(_) => return (StatusCode::UNPROCESSABLE_ENTITY, "bad file").into_response(),
    };
    let form = |part: reqwest::multipart::Part| reqwest::multipart::Form::new().part("asset", part);
    let existing = find_row(&editor.token, page.key(), &key).await;
    let response = match existing {
        Ok(Some((id, _))) => {
            client()
                .patch(format!(
                    "{}/api/collections/{COLLECTION}/records/{id}",
                    base()
                ))
                .multipart(form(part))
                .header(header::AUTHORIZATION, &editor.token)
                .send()
                .await
        }
        Ok(None) => {
            let form = reqwest::multipart::Form::new()
                .text("page", page.key().to_string())
                .text("key", key.clone())
                .part("asset", part);
            client()
                .post(format!("{}/api/collections/{COLLECTION}/records", base()))
                .multipart(form)
                .header(header::AUTHORIZATION, &editor.token)
                .send()
                .await
        }
        Err(_) => return (StatusCode::BAD_GATEWAY, "content store unavailable").into_response(),
    };
    if !matches!(response, Ok(ref response) if response.status().is_success()) {
        return (StatusCode::BAD_GATEWAY, "content store unavailable").into_response();
    }
    read::invalidate().await;
    Json(serde_json::json!({ "uploaded": key })).into_response()
}

async fn media(Path((page, key)): Path<(String, String)>) -> Response {
    let Some(page) = page_from_key(&page) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(definition) = shared::content::field(&key) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !definition.kind.is_image() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Ok(response) = client()
        .get(format!("{}/api/collections/{COLLECTION}/records", base()))
        .query(&[
            ("filter", format!("page='{}'&&key='{key}'", page.key())),
            ("perPage", "1".to_string()),
            ("skipTotal", "1".to_string()),
        ])
        .send()
        .await
    else {
        return StatusCode::BAD_GATEWAY.into_response();
    };
    let Ok(body) = response.json::<serde_json::Value>().await else {
        return StatusCode::BAD_GATEWAY.into_response();
    };
    let Some(item) = body
        .get("items")
        .and_then(|items| items.as_array())
        .and_then(|items| items.first())
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(id) = item.get("id").and_then(|id| id.as_str()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let asset = item
        .get("asset")
        .and_then(|asset| asset.as_str())
        .unwrap_or_default();
    if asset.is_empty() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Ok(file) = client()
        .get(format!("{}/api/files/{COLLECTION}/{id}/{asset}", base()))
        .send()
        .await
    else {
        return StatusCode::BAD_GATEWAY.into_response();
    };
    if !file.status().is_success() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let content_type = file
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let Ok(bytes) = file.bytes().await else {
        return StatusCode::BAD_GATEWAY.into_response();
    };
    (
        [
            (header::CONTENT_TYPE, content_type),
            (
                header::CACHE_CONTROL,
                "public, max-age=31536000, immutable".to_string(),
            ),
        ],
        bytes,
    )
        .into_response()
}

/// Reset one field with the editor's token; absent is success (the fallback returns).
pub(crate) async fn reset_field(token: &str, page: &str, key: &str) -> Result<(), ()> {
    let Ok(existing) = find_row(token, page, key).await else {
        return Err(());
    };
    let Some((id, _)) = existing else {
        return Ok(());
    };
    let response = client()
        .delete(format!(
            "{}/api/collections/{COLLECTION}/records/{id}",
            base()
        ))
        .header(header::AUTHORIZATION, token)
        .send()
        .await
        .map_err(|_| ())?;
    if response.status().is_success() {
        Ok(())
    } else {
        Err(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_rules_are_enforced() {
        assert!(validate("nope", "x").is_err());
        assert!(validate("card.image", "https://example.test/a.png").is_err());
        assert!(validate("listen.spotify", "ftp://example.test").is_err());
        assert!(validate("listen.spotify", "https://example.test/a").is_ok());
        assert!(validate("header.contact_email", "not-an-address").is_err());
        assert!(validate("card.video_id", "short").is_err());
        assert!(validate("card.video_id", "L0pX3p9YzhU").is_ok());
        assert!(validate("hero.title", "   ").is_err());
        assert!(validate("hero.title", &"x".repeat(200)).is_err());
    }

    #[test]
    fn a_page_key_must_be_known() {
        assert!(page_from_key("home").is_some());
        assert!(page_from_key("nope").is_none());
    }

    async fn mock_editors(empty: bool) -> String {
        use axum::routing::get;
        let app = axum::Router::new().route(
            "/api/collections/editors/records",
            get(move || async move {
                let items = if empty {
                    serde_json::json!([])
                } else {
                    serde_json::json!([{ "id": "editor-one" }])
                };
                axum::Json(serde_json::json!({ "items": items }))
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        format!("http://{address}")
    }

    #[test]
    fn the_state_names_setup_while_the_collection_is_empty() {
        use axum::body::Body;
        use axum::http::Request;
        use tower::ServiceExt;

        let _guard = crate::manage::test_env_lock()
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            for (empty, expected) in [(true, "setup"), (false, "login")] {
                let base = mock_editors(empty).await;
                std::env::set_var("POCKETBASE_URL", &base);
                std::env::set_var("POCKETBASE_ADMIN_TOKEN", "admin-token");
                let response = crate::manage::router()
                    .oneshot(
                        Request::builder()
                            .uri("/manage/state")
                            .body(Body::empty())
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                std::env::remove_var("POCKETBASE_URL");
                std::env::remove_var("POCKETBASE_ADMIN_TOKEN");
                assert_eq!(response.status(), axum::http::StatusCode::OK);
                let body = axum::body::to_bytes(response.into_body(), 4096)
                    .await
                    .unwrap();
                let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(body["state"], expected, "{body}");
            }
        });
    }
}
