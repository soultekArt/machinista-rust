//! Inspect content editing (ticket 0062): the preview build lists a picked element's fields and
//! saves them with the preview admin token, like the comment routes. Never compiled into prod.

use axum::extract::{Multipart, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;

use super::PreviewConfig;
use crate::content as read;
use shared::content::Content;
use shared::site::{fields_for_anchor, Page, DEFAULT_PAGE};

/// The fields that edit one prototype id, with their current values.
pub fn payload(page: Page, anchor: &str, content: &Content) -> Option<serde_json::Value> {
    let fields: Vec<_> = fields_for_anchor(page, anchor)
        .map(|field| {
            let text = content.text(field.key);
            let value = if field.kind.is_image() {
                content.image(field.key)
            } else if field.kind.background_options().is_some() && text.starts_with("image:") {
                // The sidebar's select says `image`; the uploaded file is the asset behind it.
                "image"
            } else {
                text
            };
            let mut entry = serde_json::json!({
                "key": field.key,
                "label": field.label,
                "kind": field.kind.as_str(),
                "value": value,
                "is_default": content.is_default(field.key),
            });
            if let Some(options) = field.kind.background_options() {
                entry["options"] = serde_json::json!(options
                    .iter()
                    .map(|option| serde_json::json!({
                        "value": option.value,
                        "label": option.label,
                    }))
                    .collect::<Vec<_>>());
            }
            entry
        })
        .collect();
    if fields.is_empty() {
        None
    } else {
        Some(serde_json::json!({ "page": page.key(), "anchor": anchor, "fields": fields }))
    }
}

#[derive(Deserialize)]
pub struct AnchorQuery {
    pub anchor: String,
    #[serde(default)]
    pub page: Option<String>,
}

fn requested_page(requested: Option<&str>) -> Result<Page, StatusCode> {
    let key = requested
        .filter(|key| !key.is_empty())
        .unwrap_or_else(|| DEFAULT_PAGE.key());
    Page::from_key(key).ok_or(StatusCode::UNPROCESSABLE_ENTITY)
}

pub async fn list(Query(query): Query<AnchorQuery>) -> Response {
    let Ok(page) = requested_page(query.page.as_deref()) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "unknown page").into_response();
    };
    if fields_for_anchor(page, &query.anchor).next().is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let content = read::content(page).await;
    match payload(page, &query.anchor, &content) {
        Some(payload) => Json(payload).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[derive(Deserialize)]
pub struct Save {
    #[serde(default)]
    pub page: Option<String>,
    pub values: std::collections::HashMap<String, String>,
}

#[derive(Deserialize)]
pub struct Reset {
    #[serde(default)]
    pub page: Option<String>,
    pub key: String,
}

fn token(config: &PreviewConfig) -> Option<String> {
    config
        .pocketbase_token
        .clone()
        .filter(|token| !token.is_empty())
}

/// Upload the artwork for an image field with the preview admin token (Inspect editing).
pub async fn media(State(config): State<PreviewConfig>, mut multipart: Multipart) -> Response {
    let Some(token) = token(&config) else {
        return (StatusCode::SERVICE_UNAVAILABLE, "no admin token").into_response();
    };
    let mut page = String::new();
    let mut key = String::new();
    let mut file: Option<(String, Vec<u8>)> = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        match field.name().unwrap_or_default() {
            "page" => page = field.text().await.unwrap_or_default(),
            "key" => key = field.text().await.unwrap_or_default(),
            "file" => {
                let content_type = field.content_type().unwrap_or_default().to_string();
                file = Some((
                    content_type,
                    field.bytes().await.unwrap_or_default().to_vec(),
                ));
            }
            _ => {}
        }
    }
    let Some(page) = Page::from_key(&page) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "unknown page").into_response();
    };
    let Some(definition) = shared::site::field(&key) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "unknown field").into_response();
    };
    if definition.page != page.key() {
        return (StatusCode::UNPROCESSABLE_ENTITY, "field is on another page").into_response();
    }
    if !definition.kind.accepts_media() {
        return (StatusCode::UNPROCESSABLE_ENTITY, "not an image field").into_response();
    }
    let Some((content_type, bytes)) = file else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "no file").into_response();
    };
    if !matches!(
        content_type.as_str(),
        "image/png" | "image/jpeg" | "image/webp"
    ) || bytes.is_empty()
        || bytes.len() > 5 * 1024 * 1024
    {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            "png, jpeg or webp up to 5 MB",
        )
            .into_response();
    }
    let extension = match content_type.as_str() {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        _ => "webp",
    };
    let base =
        std::env::var("POCKETBASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8090".to_string());
    let client = reqwest::Client::new();
    let existing = base.clone();
    let row = match client
        .get(format!("{existing}/api/collections/page_content/records"))
        .query(&[
            ("filter", format!("page='{}'&&key='{key}'", page.key())),
            ("perPage", "1".to_string()),
            ("skipTotal", "1".to_string()),
        ])
        .send()
        .await
    {
        Ok(response) => match response.json::<serde_json::Value>().await {
            Ok(body) => body
                .get("items")
                .and_then(|items| items.as_array())
                .and_then(|items| items.first())
                .and_then(|item| item.get("id"))
                .and_then(|id| id.as_str())
                .map(str::to_string),
            Err(_) => None,
        },
        Err(_) => None,
    };
    let Ok(part) = reqwest::multipart::Part::bytes(bytes)
        .file_name(format!("{}.{}", key.replace('.', "-"), extension))
        .mime_str(&content_type)
    else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "bad file").into_response();
    };
    let response = match row {
        Some(id) => {
            client
                .patch(format!("{base}/api/collections/page_content/records/{id}"))
                .multipart(reqwest::multipart::Form::new().part("asset", part))
                .header(header::AUTHORIZATION, &token)
                .send()
                .await
        }
        None => {
            let form = reqwest::multipart::Form::new()
                .text("page", page.key().to_string())
                .text("key", key.clone())
                .part("asset", part);
            client
                .post(format!("{base}/api/collections/page_content/records"))
                .multipart(form)
                .header(header::AUTHORIZATION, &token)
                .send()
                .await
        }
    };
    if !matches!(response, Ok(ref response) if response.status().is_success()) {
        return (StatusCode::BAD_GATEWAY, "content store unavailable").into_response();
    }
    read::invalidate().await;
    Json(serde_json::json!({ "uploaded": key })).into_response()
}

pub async fn save(State(config): State<PreviewConfig>, Json(body): Json<Save>) -> Response {
    let Some(token) = token(&config) else {
        return (StatusCode::SERVICE_UNAVAILABLE, "no admin token").into_response();
    };
    let Ok(page) = requested_page(body.page.as_deref()) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "unknown page").into_response();
    };
    for (key, value) in &body.values {
        let Some(field) = shared::site::field(key) else {
            return (StatusCode::UNPROCESSABLE_ENTITY, "unknown field").into_response();
        };
        if field.page != page.key() {
            return (StatusCode::UNPROCESSABLE_ENTITY, "field is on another page").into_response();
        }
        let Ok(clean) = crate::manage::content::validate(page.key(), key, value) else {
            return (StatusCode::UNPROCESSABLE_ENTITY, "invalid value").into_response();
        };
        if crate::manage::content::upsert(&token, page.key(), key, &clean)
            .await
            .is_err()
        {
            return (StatusCode::BAD_GATEWAY, "content store unavailable").into_response();
        }
    }
    read::invalidate().await;
    Json(serde_json::json!({ "saved": body.values.keys().collect::<Vec<_>>() })).into_response()
}

pub async fn reset(State(config): State<PreviewConfig>, Json(body): Json<Reset>) -> Response {
    let Some(token) = token(&config) else {
        return (StatusCode::SERVICE_UNAVAILABLE, "no admin token").into_response();
    };
    let Ok(page) = requested_page(body.page.as_deref()) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "unknown page").into_response();
    };
    let Some(field) = shared::site::field(&body.key) else {
        return (StatusCode::UNPROCESSABLE_ENTITY, "unknown field").into_response();
    };
    if field.page != page.key() {
        return (StatusCode::UNPROCESSABLE_ENTITY, "field is on another page").into_response();
    }
    if crate::manage::content::reset_field(&token, page.key(), &body.key)
        .await
        .is_err()
    {
        return (StatusCode::BAD_GATEWAY, "content store unavailable").into_response();
    }
    read::invalidate().await;
    Json(serde_json::json!({ "reset": body.key })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::content::Value;

    #[test]
    fn a_card_anchor_lists_its_fields_with_values() {
        let mut content = shared::site::content();
        content.insert("card.alt", Value::Text("saved alt".into()));
        let payload = payload(DEFAULT_PAGE, "tarot-card", &content).expect("anchored");
        let fields = payload["fields"].as_array().unwrap();
        assert_eq!(fields.len(), 3);
        assert_eq!(fields[1]["key"], "card.alt");
        assert_eq!(fields[1]["value"], "saved alt");
        assert_eq!(fields[1]["is_default"], false);
        assert_eq!(fields[0]["is_default"], true);
    }

    #[test]
    fn a_background_field_carries_its_options() {
        let background =
            payload(DEFAULT_PAGE, "home-hero", &shared::site::content()).expect("anchored");
        let fields = background["fields"].as_array().unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0]["key"], "hero.background");
        assert_eq!(fields[0]["kind"], "background");
        assert_eq!(fields[0]["value"], "shader:sand");
        let options = fields[0]["options"].as_array().expect("options");
        assert!(options.iter().any(|option| option["value"] == "image"));
        assert!(options
            .iter()
            .any(|option| option["value"] == "shader:sand"));

        let text = payload(DEFAULT_PAGE, "hero-title", &shared::site::content()).expect("title");
        assert!(text["fields"][0].get("options").is_none());
    }

    #[test]
    fn an_unknown_anchor_has_no_payload() {
        assert!(payload(DEFAULT_PAGE, "nope", &shared::site::content()).is_none());
    }

    #[test]
    fn a_page_defaults_and_an_unknown_page_is_refused() {
        assert_eq!(requested_page(None).unwrap(), DEFAULT_PAGE);
        assert!(requested_page(Some("")).is_ok());
        assert!(requested_page(Some("nope")).is_err());
    }
}
