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

/// The review run the sidebar is showing.
pub async fn current_run() -> impl IntoResponse {
    Json(serde_json::json!({ "run": shared::current_run() }))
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
