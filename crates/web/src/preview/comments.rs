//! The review comment store: the same PocketBase collection, filters and statuses as before the
//! Dioxus port. The admin token stays server-side; without it the routes answer 503.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response, Result},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use super::PreviewConfig;

pub const COLLECTION: &str = "prototype_comments";

/// Select keys in PocketBase 0.40 take no dashes; labels (UI) may.
pub const DEFAULT_STATUS: &str = "open";

/// Statuses that no longer need action: hidden from the sidebar unless the ALL scope is on.
pub const DEFAULT_HIDDEN_STATUSES: &[&str] = &[
    "in_progress",
    "prototype_ready",
    "implemented",
    "validated",
    "wontfix",
    "archived",
];

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Comment {
    pub id: String,
    pub view: String,
    pub element_id: String,
    pub proto_path: String,
    pub body: String,
    pub status: String,
    /// The ticket this comment is work for; empty when it is not linked yet.
    pub ticket: String,
}

#[derive(Debug, Deserialize)]
pub struct NewComment {
    pub view: String,
    pub element_id: String,
    pub proto_path: String,
    pub body: String,
}

impl NewComment {
    fn validate(&self) -> Result<(), &'static str> {
        let short = |s: &str| !s.is_empty() && s.len() <= 120;
        if !short(&self.view) || !short(&self.element_id) || self.proto_path.len() > 120 {
            return Err("view and element id are required");
        }
        let body = self.body.trim();
        if body.is_empty() || body.len() > 4000 {
            return Err("comment must be between 1 and 4000 characters");
        }
        Ok(())
    }
}

/// PocketBase filter for the sidebar. `active` and `all` stay within one review run; comments
/// from older runs are reached from `SPEC/archive`, not from the current preview.
/// - `active` (default): the current run, comments that still need action.
/// - `all`: the current run, every status except `archived`.
/// - `open`: every run, comments that still need action.
pub fn list_filter(view: &str, run: &str, scope: &str) -> String {
    let mut parts = vec![format!("view = \"{view}\"")];
    if scope != "open" {
        parts.push(format!("run = \"{run}\""));
    }
    if scope == "all" {
        parts.push("status != \"archived\"".to_string());
    } else {
        parts.extend(
            DEFAULT_HIDDEN_STATUSES
                .iter()
                .map(|status| format!("status != \"{status}\"")),
        );
    }
    parts.join(" && ")
}

pub fn record_payload(comment: &NewComment) -> Value {
    serde_json::json!({
        "view": comment.view,
        "element_id": comment.element_id,
        "proto_path": comment.proto_path,
        "body": comment.body.trim(),
        "status": DEFAULT_STATUS,
        // Without a run a fresh comment matches no scope and never shows up.
        "run": shared::current_run(),
    })
}

fn parse_records(records: &[Value]) -> Vec<Comment> {
    let field = |r: &Value, k: &str| {
        r.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    records
        .iter()
        .map(|r| Comment {
            id: field(r, "id"),
            view: field(r, "view"),
            element_id: field(r, "element_id"),
            proto_path: field(r, "proto_path"),
            body: field(r, "body"),
            status: field(r, "status"),
            ticket: field(r, "ticket"),
        })
        .collect()
}

struct PocketBaseCall {
    method: reqwest::Method,
    path: String,
    body: Option<Value>,
}

async fn call(cfg: &PreviewConfig, call: PocketBaseCall) -> Result<Value, Box<Response>> {
    let Some(token) = cfg.pocketbase_token.as_deref() else {
        return Err(Box::new(
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "POCKETBASE_ADMIN_TOKEN is not set",
            )
                .into_response(),
        ));
    };

    let mut request = reqwest::Client::new()
        .request(
            call.method.clone(),
            format!(
                "{}/api/collections/{COLLECTION}/records{}",
                cfg.pocketbase_url, call.path
            ),
        )
        .bearer_auth(token);
    if let Some(body) = call.body.clone() {
        request = request.json(&body);
    }
    match request.send().await {
        Ok(response) if response.status().is_success() => match response.json().await {
            Ok(value) => Ok(value),
            Err(err) => {
                tracing::warn!("PocketBase answered with a body that is not JSON: {err}");
                Err(Box::new(StatusCode::BAD_GATEWAY.into_response()))
            }
        },
        Ok(response) => {
            let status = response.status();
            tracing::warn!(
                "PocketBase returned {status} for {} {}",
                call.method,
                call.path
            );
            Err(Box::new(
                (
                    StatusCode::BAD_GATEWAY,
                    format!("PocketBase returned {status}"),
                )
                    .into_response(),
            ))
        }
        Err(err) => {
            tracing::warn!(
                "PocketBase request failed ({} {}): {err}",
                call.method,
                call.path
            );
            Err(Box::new(StatusCode::BAD_GATEWAY.into_response()))
        }
    }
}

pub async fn list_comments(
    State(cfg): State<PreviewConfig>,
    Query(params): Query<HashMap<String, String>>,
) -> Response {
    let view = params.get("view").cloned().unwrap_or_default();
    if view.is_empty() || view.len() > 120 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let scope = match params.get("scope").map(String::as_str) {
        Some(scope @ ("open" | "all" | "active")) => scope,
        // `closed=1` was the pre-run filter; keep it working as "all".
        _ if matches!(params.get("closed").map(String::as_str), Some("1" | "true")) => "all",
        _ => "active",
    };
    let run = params
        .get("run")
        .filter(|run| !run.is_empty() && run.len() <= 40)
        .map(String::as_str)
        .unwrap_or_else(|| shared::current_run());
    let filter = urlencode(&list_filter(&view, run, scope));
    let result = call(
        &cfg,
        PocketBaseCall {
            method: reqwest::Method::GET,
            // `sort=created` is rejected by PocketBase 0.40; the UI orders by creation anyway.
            path: format!("?perPage=200&filter={filter}"),
            body: None,
        },
    )
    .await;
    match result {
        Ok(value) => {
            let records = value
                .get("items")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            Json(parse_records(&records)).into_response()
        }
        Err(response) => *response,
    }
}

pub async fn create_comment(
    State(cfg): State<PreviewConfig>,
    Json(comment): Json<NewComment>,
) -> Response {
    if let Err(message) = comment.validate() {
        return (StatusCode::UNPROCESSABLE_ENTITY, message).into_response();
    }
    let result = call(
        &cfg,
        PocketBaseCall {
            method: reqwest::Method::POST,
            path: String::new(),
            body: Some(record_payload(&comment)),
        },
    )
    .await;
    match result {
        Ok(value) => (StatusCode::CREATED, Json(parse_records(&[value]))).into_response(),
        Err(response) => *response,
    }
}

/// `POST /__preview/comments/:id/archive` - marks a comment `archived`, with the server's token.
pub async fn archive_comment(State(cfg): State<PreviewConfig>, Path(id): Path<String>) -> Response {
    if !super::is_safe_name(&id) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let result = call(
        &cfg,
        PocketBaseCall {
            method: reqwest::Method::PATCH,
            path: format!("/{id}"),
            body: Some(serde_json::json!({ "status": "archived" })),
        },
    )
    .await;
    match result {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(response) => *response,
    }
}

/// A partial update from the sidebar: the flow status and the ticket the comment is work for.
#[derive(Debug, Default, Deserialize)]
pub struct CommentPatch {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub ticket: Option<String>,
}

impl CommentPatch {
    fn validate(&self) -> Result<(), &'static str> {
        if self.status.is_none() && self.ticket.is_none() {
            return Err("send a status or a ticket");
        }
        if let Some(status) = &self.status {
            let known = shared::COMMENT_STATUSES
                .iter()
                .any(|(key, _)| key == status);
            // Archiving is its own route: a flow-status PATCH never writes `archived`.
            if !known || status == "archived" {
                return Err("unknown status");
            }
        }
        if let Some(ticket) = &self.ticket {
            let four_digits = ticket.len() == 4 && ticket.chars().all(|c| c.is_ascii_digit());
            if !ticket.is_empty() && !four_digits {
                return Err("a ticket is four digits");
            }
        }
        Ok(())
    }

    fn payload(&self) -> Value {
        let mut payload = serde_json::Map::new();
        if let Some(status) = &self.status {
            payload.insert("status".into(), Value::String(status.clone()));
        }
        if let Some(ticket) = &self.ticket {
            payload.insert("ticket".into(), Value::String(ticket.clone()));
        }
        Value::Object(payload)
    }
}

/// `PATCH /__preview/comments/:id` - the flow status and the ticket link, with the server's token.
pub async fn update_comment(
    State(cfg): State<PreviewConfig>,
    Path(id): Path<String>,
    Json(patch): Json<CommentPatch>,
) -> Response {
    if !super::is_safe_name(&id) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    if let Err(message) = patch.validate() {
        return (StatusCode::UNPROCESSABLE_ENTITY, message).into_response();
    }
    let result = call(
        &cfg,
        PocketBaseCall {
            method: reqwest::Method::PATCH,
            path: format!("/{id}"),
            body: Some(patch.payload()),
        },
    )
    .await;
    match result {
        Ok(value) => (StatusCode::OK, Json(parse_records(&[value]))).into_response(),
        Err(response) => *response,
    }
}

/// The review run the sidebar is showing.
pub async fn current_run() -> impl IntoResponse {
    let run = shared::current_run();
    Json(serde_json::json!({ "run": run, "label": shared::run_label(run) }))
}

pub fn urlencode(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview::router_with;
    use axum::body::Body;
    use axum::http::{header, Request};
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    /// One request the mock PocketBase received, so the test checks what the route wrote.
    #[derive(Debug, Default)]
    struct Captured {
        method: String,
        path: String,
        body: Value,
    }

    /// A stand-in PocketBase: records every request and answers `record`.
    async fn mock_pocketbase(record: Value) -> (String, Arc<Mutex<Vec<Captured>>>) {
        let captured = Arc::new(Mutex::new(Vec::new()));
        let sink = captured.clone();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = axum::Router::new()
            .fallback(
                move |axum::extract::State(record): axum::extract::State<Value>,
                      request: Request<Body>| async move {
                    let method = request.method().to_string();
                    let path = request.uri().path().to_string();
                    let bytes = axum::body::to_bytes(request.into_body(), 64 * 1024)
                        .await
                        .unwrap();
                    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                    sink.lock().unwrap().push(Captured { method, path, body });
                    Json(record)
                },
            )
            .with_state(record);
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        (format!("http://{address}"), captured)
    }

    fn config(base: &str, token: Option<&str>) -> PreviewConfig {
        PreviewConfig {
            html_dirs: Vec::new(),
            pocketbase_url: base.to_string(),
            pocketbase_token: token.map(str::to_string),
            serve_url: "http://127.0.0.1:9".to_string(),
        }
    }

    async fn patch(cfg: PreviewConfig, id: &str, body: &str) -> Response {
        router_with(cfg)
            .oneshot(
                Request::builder()
                    .method("PATCH")
                    .uri(format!("/__preview/comments/{id}"))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    async fn body_text(response: Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    fn stored_comment(status: &str, ticket: &str) -> Value {
        serde_json::json!({
            "id": "abc123",
            "view": "index",
            "element_id": "home-hero",
            "proto_path": "home.hero",
            "body": "the crop is off",
            "status": status,
            "ticket": ticket,
        })
    }

    #[tokio::test]
    async fn the_run_endpoint_names_the_run() {
        let response = router_with(config("http://127.0.0.1:9", None))
            .oneshot(
                Request::builder()
                    .uri("/__preview/run")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let text = body_text(response).await;
        assert!(
            text.contains(&format!("\"run\":\"{}\"", shared::current_run())),
            "{text}"
        );
        assert!(
            text.contains(&format!(
                "\"label\":\"{}\"",
                shared::run_label(shared::current_run())
            )),
            "{text}"
        );
    }

    #[tokio::test]
    async fn a_status_patch_reaches_pocketbase_and_is_returned() {
        let (base, captured) = mock_pocketbase(stored_comment("implemented", "")).await;
        let response = patch(
            config(&base, Some("test-token")),
            "abc123",
            r#"{"status":"implemented"}"#,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let text = body_text(response).await;
        assert!(
            !text.contains("test-token"),
            "the token must never reach the browser"
        );
        assert!(text.contains("\"status\":\"implemented\""), "{text}");
        let calls = captured.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].method, "PATCH");
        assert!(
            calls[0].path.ends_with("/records/abc123"),
            "{}",
            calls[0].path
        );
        assert_eq!(
            calls[0].body,
            serde_json::json!({ "status": "implemented" })
        );
    }

    #[test]
    fn a_new_comment_is_open_and_carries_the_current_run() {
        let payload = record_payload(&NewComment {
            view: "index".into(),
            element_id: "home-hero".into(),
            proto_path: "home.hero".into(),
            body: "  fix the crop  ".into(),
        });
        assert_eq!(payload["status"], DEFAULT_STATUS);
        assert_eq!(payload["run"], shared::current_run());
        assert_eq!(payload["body"], "fix the crop");
    }

    #[tokio::test]
    async fn a_ticket_patch_is_stored_and_returned() {
        let (base, captured) = mock_pocketbase(stored_comment("open", "0023")).await;
        let response = patch(
            config(&base, Some("test-token")),
            "abc123",
            r#"{"ticket":"0023"}"#,
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let text = body_text(response).await;
        assert!(text.contains("\"ticket\":\"0023\""), "{text}");
        assert_eq!(
            captured.lock().unwrap()[0].body,
            serde_json::json!({ "ticket": "0023" })
        );
    }

    #[tokio::test]
    async fn an_unknown_status_is_refused_before_pocketbase() {
        let (base, captured) = mock_pocketbase(stored_comment("open", "")).await;
        let response = patch(
            config(&base, Some("test-token")),
            "abc123",
            r#"{"status":"nope"}"#,
        )
        .await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert!(captured.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_flow_patch_never_archives() {
        let (base, captured) = mock_pocketbase(stored_comment("open", "")).await;
        let response = patch(
            config(&base, Some("test-token")),
            "abc123",
            r#"{"status":"archived"}"#,
        )
        .await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert!(captured.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn an_empty_patch_is_refused() {
        let (base, captured) = mock_pocketbase(stored_comment("open", "")).await;
        let response = patch(config(&base, Some("test-token")), "abc123", "{}").await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert!(captured.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_malformed_ticket_is_refused() {
        let (base, captured) = mock_pocketbase(stored_comment("open", "")).await;
        for ticket in ["23", "00231", "abcd", "00 23"] {
            let body = format!(r#"{{"ticket":"{ticket}"}}"#);
            let response = patch(config(&base, Some("test-token")), "abc123", &body).await;
            assert_eq!(
                response.status(),
                StatusCode::UNPROCESSABLE_ENTITY,
                "{ticket}"
            );
        }
        assert!(captured.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_patch_without_a_token_answers_503() {
        let response = patch(
            config("http://127.0.0.1:9", None),
            "abc123",
            r#"{"status":"validated"}"#,
        )
        .await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let text = body_text(response).await;
        assert!(!text.contains("test-token"));
    }

    #[tokio::test]
    async fn an_unsafe_id_is_refused() {
        let (base, captured) = mock_pocketbase(stored_comment("open", "")).await;
        let response = patch(
            config(&base, Some("test-token")),
            "ABC",
            r#"{"status":"validated"}"#,
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert!(captured.lock().unwrap().is_empty());
    }

    #[test]
    fn every_status_except_open_is_hidden_by_default() {
        for (key, _) in shared::COMMENT_STATUSES {
            if key != "open" {
                assert!(
                    DEFAULT_HIDDEN_STATUSES.contains(&key),
                    "{key} would leak into This run"
                );
            }
        }
        assert_eq!(
            DEFAULT_HIDDEN_STATUSES.len(),
            shared::COMMENT_STATUSES.len() - 1
        );
    }

    #[test]
    fn the_active_scope_hides_every_flow_status() {
        let filter = list_filter("index", "r001", "active");
        for status in DEFAULT_HIDDEN_STATUSES {
            assert!(
                filter.contains(&format!("status != \"{status}\"")),
                "{status}"
            );
        }
        assert!(filter.contains("run = \"r001\""));
    }

    #[test]
    fn the_open_scope_spans_runs_but_still_hides_archived() {
        let filter = list_filter("index", "r001", "open");
        assert!(!filter.contains("run = \""));
        assert!(filter.contains("status != \"archived\""));
    }

    #[test]
    fn an_empty_comment_is_refused() {
        let comment = NewComment {
            view: "index".into(),
            element_id: "home-hero".into(),
            proto_path: "home.hero".into(),
            body: "   ".into(),
        };
        assert!(comment.validate().is_err());
    }
}
