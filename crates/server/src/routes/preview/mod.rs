//! Review tooling: prototype viewer and inspect sidebar. Only compiled with `preview`.

use axum::{
    extract::Query,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
    Json, Router,
};
use maud::{html, Markup};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone)]
pub struct PreviewConfig {
    /// Directories holding the prototype HTML files, searched in order, e.g. `SPEC/html`.
    pub html_dirs: Vec<std::path::PathBuf>,
    /// PocketBase base URL, e.g. `http://pocketbase:8090`.
    pub pocketbase_url: String,
    /// Admin token used server-side only; it never reaches the browser.
    pub pocketbase_token: Option<String>,
}

impl PreviewConfig {
    pub fn from_env() -> PreviewConfig {
        PreviewConfig {
            html_dirs: std::env::var("SPEC_HTML_DIR")
                .unwrap_or_else(|_| "SPEC/html".into())
                .split(':')
                .filter(|dir| !dir.is_empty())
                .map(std::path::PathBuf::from)
                .collect(),
            pocketbase_url: std::env::var("POCKETBASE_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:8090".into()),
            pocketbase_token: std::env::var("POCKETBASE_ADMIN_TOKEN")
                .ok()
                .filter(|t| !t.is_empty()),
        }
    }
}

/// First directory that has `<name>.html`; the prototype is never copied, only read.
pub async fn find_prototype(dirs: &[std::path::PathBuf], name: &str) -> Option<String> {
    for dir in dirs {
        if let Ok(html) = tokio::fs::read_to_string(dir.join(format!("{name}.html"))).await {
            return Some(html);
        }
    }
    None
}

pub fn router(config: PreviewConfig) -> Router {
    Router::new()
        .route("/__preview/prototype/:name", get(prototype).head(prototype))
        .route("/__preview/inspect.js", get(inspect_js))
        .route("/__preview/run", get(current_run))
        .route(
            "/__preview/comments",
            get(list_comments).post(create_comment),
        )
        // Archiving is the one status change the UI needs (a check or a human retracts a comment);
        // statuses that mark progress are the agent's, through `apply-comments`.
        .route(
            "/__preview/comments/:id/archive",
            axum::routing::post(archive_comment),
        )
        .with_state(config)
}

/// Only `[a-z0-9_-]` names reach the filesystem, so traversal is impossible.
fn is_safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// The raw prototype, with the picker and one shell notice. `?path=` is the page the shell returns
/// to while the prototype is showing, because the review bar is that page's (its view is the
/// prototype's name, not its route).
async fn prototype(
    Query(query): Query<std::collections::HashMap<String, String>>,
    State(cfg): State<PreviewConfig>,
    axum::extract::Path(name): axum::extract::Path<String>,
) -> Response {
    if !is_safe_name(&name) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match find_prototype(&cfg.html_dirs, &name).await {
        Some(html) => {
            let page_path = query
                .get("path")
                .filter(|path| path.starts_with('/') && !path.starts_with("//"))
                .map(String::as_str)
                .unwrap_or("/");
            Html(with_picker(html) + &frame_notice(page_path)).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Tells the shell which page it is showing, so **Prototype** comes back to that page. Not part of
/// the prototype file: the prototype document stays the raw HTML.
fn frame_notice(page_path: &str) -> String {
    // JSON does not escape `<`, so a path holding `</script>` would close the tag: escape it.
    let path = serde_json::to_string(page_path)
        .unwrap_or_else(|_| "\"/\"".to_string())
        .replace('<', "\\u003c");
    format!("<script>parent.postMessage({{ type: 'preview-frame', path: {path} }}, location.origin);</script>")
}

/// The inspect script's URL. It is loaded on every page, so a change to it must not be served from
/// a browser cache: the content hash changes the URL with the content.
pub fn inspect_js_src() -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in INSPECT_JS.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("/__preview/inspect.js?v={hash:016x}")
}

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

pub const COLLECTION: &str = "prototype_comments";

/// Statuses that no longer need action: hidden from the sidebar unless the ALL scope is on.
pub const DEFAULT_HIDDEN_STATUSES: &[&str] = &[
    "in_progress",
    "prototype_ready",
    "implemented",
    "validated",
    "wontfix",
    "archived",
];

/// PocketBase filter for the sidebar. `active` and `all` stay within one review run; comments
/// from older runs are reached from `SPEC/archive`, not from the current preview.
/// - `active` (default): the current run, comments that still need action.
/// - `all`: the current run, every status except `archived` (validated, skipped, in progress and
///   implemented included).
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

/// Visibility of a status in a scope, for the filter tests. Mirrors `list_filter`.
#[cfg(test)]
fn status_visibility(scope: &str, status: &str) -> StatusVisibility {
    let visible = match scope {
        "all" => status != "archived",
        _ => !DEFAULT_HIDDEN_STATUSES.contains(&status),
    };
    if visible {
        StatusVisibility::Shown
    } else {
        StatusVisibility::Hidden
    }
}

/// Visibility of one status in one scope, for the filter tests.
#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StatusVisibility {
    Shown,
    Hidden,
}

#[cfg(test)]
use StatusVisibility::{Hidden, Shown};

// Select keys in PocketBase 0.40 take no dashes; labels (UI) may.
pub const DEFAULT_STATUS: &str = "open";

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

impl PocketBaseCall {
    /// What a log line names: the query or record path, or "the collection" for a write.
    fn path_or_collection(&self) -> String {
        if self.path.is_empty() {
            format!("/{COLLECTION}")
        } else {
            self.path.clone()
        }
    }
}

async fn call(cfg: &PreviewConfig, call: PocketBaseCall) -> Result<Value, Box<Response>> {
    let token = cfg.pocketbase_token.as_deref().ok_or_else(|| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "POCKETBASE_ADMIN_TOKEN is not set",
        )
            .into_response()
    })?;

    let method = call.method.clone();
    let mut request = reqwest::Client::new()
        .request(
            method,
            format!(
                "{}/api/collections/{COLLECTION}/records{}",
                cfg.pocketbase_url, call.path
            ),
        )
        .bearer_auth(token);
    if let Some(body) = call.body.clone() {
        request = request.json(&body);
    }
    let response = request.send().await;
    // Every failure below reaches the browser as the same 502, so the reason is logged here.
    let failed = |response: Response| Err(Box::new(response));
    match response {
        Ok(r) if r.status().is_success() => match r.json().await {
            Ok(value) => Ok(value),
            Err(err) => {
                tracing::warn!("PocketBase answered with a body that is not JSON: {err}");
                Err(Box::new(StatusCode::BAD_GATEWAY.into_response()))
            }
        },
        Ok(r) => {
            let status = r.status();
            tracing::warn!(
                "PocketBase returned {} for {} {}",
                status,
                call.method,
                call.path_or_collection()
            );
            failed(
                (
                    StatusCode::BAD_GATEWAY,
                    format!("PocketBase returned {status}"),
                )
                    .into_response(),
            )
        }
        Err(err) => {
            tracing::warn!(
                "PocketBase request failed ({} {}): {err}",
                call.method,
                call.path_or_collection()
            );
            failed(StatusCode::BAD_GATEWAY.into_response())
        }
    }
}

async fn list_comments(
    State(cfg): State<PreviewConfig>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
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

async fn create_comment(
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

fn urlencode(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}

async fn current_run() -> impl IntoResponse {
    let run = shared::current_run();
    Json(serde_json::json!({ "run": run, "label": shared::run_label(run) }))
}

async fn inspect_js() -> impl IntoResponse {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/javascript; charset=utf-8",
        )],
        INSPECT_JS,
    )
}

/// Styles of the review shell. The bar and the sidebar are the shell's chrome; the reviewed page is
/// loaded inside a device frame with no review chrome, so switching content cannot move the wrapper.
pub const SHELL_CSS: &str = r###"
:root {
  --bar-h: 2.25rem;
  --side-w: 0px;
  --ink: #0A0A0A;
  --amber: #DAA144;
  --surface: #141414;
  --raised: #1F1F1F;
  --border: #2A2A2A;
  --text: #F5F5F5;
  --muted: #9CA3AF;
  --danger: #DC2626;
  --success: #16A34A;
}
/* The shell document is chrome only: its one page is inside the frame, at its own viewport. */
html, body { margin: 0; background: var(--ink); }
#preview-bar {
  /* Laid over the page, not taking width: the frame measures the same as its own document. */
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  z-index: 50;
  box-sizing: border-box;
  height: var(--bar-h);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding: 0 1rem;
  background: var(--amber);
  color: var(--ink);
  font-family: ui-monospace, monospace;
  font-size: 0.75rem;
  text-transform: uppercase;
  letter-spacing: 0.1em;
}
#preview-bar .actions { display: flex; gap: 0.5rem; }
#preview-bar button {
  box-sizing: border-box;
  border: 2px solid currentColor;
  padding: 0.25rem 0.75rem;
  background: transparent;
  color: inherit;
  font: inherit;
  text-transform: inherit;
  letter-spacing: inherit;
  cursor: pointer;
  transition: background-color 150ms, color 150ms;
}
#preview-bar button:hover { background: rgb(10 10 10 / 0.15); }
#preview-bar button:active,
#preview-bar button[aria-pressed="true"] { background: var(--ink); color: var(--amber); }
#preview-bar button:focus-visible { outline: 4px solid var(--ink); outline-offset: 2px; }
/* Inspect hovers over the page: the frame keeps its preset width and position, the sidebar floats
   above its right edge and never reflows what is being reviewed. */
:root[data-side="open"] { --side-w: min(24rem, 100vw); }
#preview-frame {
  position: fixed;
  top: var(--bar-h);
  bottom: 0;
  left: 50%;
  transform: translateX(-50%);
  z-index: 10;
  border: 0;
  background: var(--ink);
  width: min(var(--screen-w, 100vw), 100vw);
  height: calc(100vh - var(--bar-h));
}
#preview-frame[data-screen="tablet"] { --screen-w: 768px; }
#preview-frame[data-screen="mobile"] { --screen-w: 375px; }
/* The page's own colours, for the sidebar's chrome it builds at runtime. */
#preview-inspect {
  position: fixed;
  top: var(--bar-h);
  right: 0;
  bottom: 0;
  /* Above the frame: an overlay, so the page under review is covered, never reflowed. */
  /* Above the frame: an overlay, so the page under review is covered, never reflowed. */
  z-index: 30;
  box-shadow: -8px 0 24px rgb(0 0 0 / 0.45);
  box-sizing: border-box;
  width: var(--side-w);
  overflow-y: auto;
  background: var(--surface);
  border-left: 2px solid var(--border);
  color: var(--text);
  font-family: system-ui, sans-serif;
  font-size: 0.875rem;
  padding: 1rem;
}
#preview-inspect[hidden], #preview-frame[hidden], #preview-bar [hidden] { display: none; }
#preview-inspect h2 { margin: 0 0 0.25rem; font-size: 1.25rem; }
#preview-inspect p, #preview-inspect ul { margin: 0 0 0.75rem; }
#preview-inspect ul { padding: 0; list-style: none; }
#preview-inspect .meta {
  margin: 0 0 0.75rem;
  color: var(--muted);
  font-family: ui-monospace, monospace;
  font-size: 0.7rem;
  text-transform: uppercase;
  letter-spacing: 0.08em;
}
#preview-inspect .danger { color: var(--danger); }
#preview-inspect .success { color: var(--success); }
#preview-inspect .chips,
#preview-inspect .screens { display: flex; flex-wrap: wrap; gap: 0.5rem; margin-bottom: 0.75rem; }
#preview-inspect .screens { margin-bottom: 1rem; padding-bottom: 0.75rem; border-bottom: 2px solid var(--border); }
#preview-inspect .chip {
  border: 2px solid var(--border);
  padding: 0.25rem 0.5rem;
  background: transparent;
  color: var(--text);
  font: inherit;
  font-family: ui-monospace, monospace;
  font-size: 0.7rem;
  text-transform: uppercase;
  cursor: pointer;
}
#preview-inspect .chip[aria-pressed="true"] { background: var(--text); color: var(--ink); border-color: var(--text); }
#preview-inspect .picked {
  border: 2px solid var(--border);
  padding: 0.75rem;
  margin-bottom: 1rem;
  color: var(--muted);
  font-family: ui-monospace, monospace;
  font-size: 0.72rem;
}
#preview-inspect .picked[data-state="selected"] { color: var(--text); border-color: var(--text); }
#preview-inspect textarea {
  box-sizing: border-box;
  width: 100%;
  margin-bottom: 0.5rem;
  padding: 0.5rem;
  background: var(--ink);
  border: 2px solid var(--border);
  color: var(--text);
  font: inherit;
  resize: vertical;
}
#preview-inspect .save {
  margin-bottom: 1rem;
  border: 2px solid var(--text);
  padding: 0.25rem 1rem;
  background: var(--text);
  color: var(--ink);
  font: inherit;
  font-family: ui-monospace, monospace;
  font-size: 0.7rem;
  text-transform: uppercase;
  letter-spacing: 0.08em;
  cursor: pointer;
}
#preview-inspect .save:hover { background: var(--amber); border-color: var(--amber); }
#preview-inspect .comment { border: 2px solid var(--border); padding: 0.75rem; margin-bottom: 0.75rem; }
#preview-inspect .comment p:last-child { margin-bottom: 0; }
"###;

/// Device widths the shell can render its frame at.
pub const SCREENS: &[(&str, &str)] = &[
    ("desktop", "Desktop"),
    ("tablet", "Tablet"),
    ("mobile", "Mobile"),
];

/// The frame's document: an app page with the picker added, nothing else changed.
/// `POST /__preview/comments/:id/archive` - marks a comment `archived`, with the server's token.
async fn archive_comment(
    State(cfg): State<PreviewConfig>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Response {
    if !is_safe_name(&id) {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let body = serde_json::json!({ "status": "archived" });
    let result = call(
        &cfg,
        PocketBaseCall {
            method: reqwest::Method::PATCH,
            path: format!("/{id}"),
            body: Some(body),
        },
    )
    .await;
    match result {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(response) => *response,
    }
}

pub async fn add_picker(inner: Response) -> Response {
    let is_html = inner
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"));
    if !is_html || !inner.status().is_success() {
        return inner;
    }
    let (mut parts, body) = inner.into_parts();
    let Ok(bytes) = axum::body::to_bytes(body, 8 * 1024 * 1024).await else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "page too large").into_response();
    };
    let page = with_picker(String::from_utf8_lossy(&bytes).into_owned());
    parts.headers.remove(axum::http::header::CONTENT_LENGTH);
    Response::from_parts(parts, axum::body::Body::from(page))
}

/// Wraps an app response in the review shell: the page's own document, with the shell's `<style>`
/// added to its `<head>` and the bar placed before its `<body>`. The page itself keeps no review
/// chrome, so the same document is what the app frame and the prototype frame show.
/// The frame's URL is the request's own path (`app_path`), not a per-page argument: a route's view
/// name and its route are separate facts (a view can be renamed without its URL moving).
/// Fragments, errors and non-HTML bodies pass through untouched.
pub async fn wrap_page(uri: &axum::http::Uri, view: &str, inner: Response) -> Response {
    let is_html = inner
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("text/html"));
    let is_fragment = uri
        .query()
        .is_some_and(|query| query.split('&').any(|pair| pair.starts_with("hx-")));
    if !is_html || is_fragment || !inner.status().is_success() {
        return inner;
    }
    let (parts, body) = inner.into_parts();
    let bytes = match axum::body::to_bytes(body, 8 * 1024 * 1024).await {
        Ok(bytes) => bytes,
        // Too large to rewrite: the shell cannot show it, and losing it would be worse.
        Err(_) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, "page too large to wrap").into_response()
        }
    };
    let page = String::from_utf8_lossy(&bytes).into_owned();
    let html_dirs = PreviewConfig::from_env().html_dirs;
    let has_prototype = find_prototype(&html_dirs, view).await.is_some();
    let page_path = app_path(uri);
    let shell = shell_markup(view, &page_path, has_prototype).into_string();
    let mut response =
        Response::from_parts(parts, axum::body::Body::from(inject_shell(&page, &shell)));
    response
        .headers_mut()
        .remove(axum::http::header::CONTENT_LENGTH);
    response
}

/// The page a shell wraps: its own route when the app has one, else the home route (an unknown path
/// falls back to `/`, the shell then shows the app's own 404 inside the frame).
pub fn app_path(uri: &axum::http::Uri) -> String {
    match uri.path() {
        "/about" => "/about".to_string(),
        _ => "/".to_string(),
    }
}

/// The shell's markup for a page: its style, the bar, the frame and the sidebar. The frame starts
/// on the page's clean route (`/`), so the shell never loads itself.
///
/// `has_prototype` decides whether the Prototype toggle is offered: without the file the button
/// would load a 404. `path` is the frame's own URL, which the shell returns to after a prototype.
pub fn shell_markup(view: &str, path: &str, has_prototype: bool) -> Markup {
    html! {
        div id="preview-bar" {
            span { "Preview mode" }
            div class="actions" {
                // A toggle: `aria-pressed` is the only source of the darkened state, here and for
                // Inspect - which is also the shell's state, not the page's.
                @if has_prototype {
                    button type="button" data-preview-action="prototype" aria-controls="preview-frame"
                           aria-pressed="false" { "Prototype" }
                }
                button type="button" data-preview-action="inspect" aria-controls="preview-inspect"
                       aria-pressed="false" { "Inspect" }
            }
        }
        // The reviewed page, and the shell's only content. `?__preview_frame=1` makes the handler
        // answer the clean document: the frame shows the page, never a second shell.
        // Named, so a frame driven by a link stays the frame.
        iframe id="preview-frame" name="preview-frame" title="Reviewed page" data-view=(view) data-path=(path)
               data-display="app" data-screen="desktop" src={ (path) "?__preview_frame=1" } {}
        aside id="preview-inspect" data-view=(view) aria-label="Review comments" hidden {}
        script src=(inspect_js_src()) defer {}
    }
}

#[cfg(test)]
/// The wrapper is private; the layout tests pin its contract through this alias.
pub fn inject_shell_for_test(page: &str, shell: &str) -> String {
    inject_shell(page, shell)
}

/// The shell document: the page's own `<head>` (title, fonts, Tailwind) plus the shell stylesheet,
/// then the chrome - bar, frame, sidebar - and nothing of the page itself. The page is shown by the
/// frame loading the clean route, so it renders once, at its own viewport, never twice.
fn inject_shell(page: &str, shell: &str) -> String {
    let mut out = String::with_capacity(page.len() + shell.len() + SHELL_CSS.len() + 64);
    let root = page.find("<html");
    let root_end = root.and_then(|i| page[i..].find('>').map(|j| i + j));
    let head = page.find("</head>");
    let body = page
        .find("<body")
        .and_then(|i| page[i..].find('>').map(|j| i + j + 1));
    match (root, root_end, head, body) {
        (Some(root), Some(_), Some(head), Some(body)) => {
            out.push_str(&page[..root]);
            out.push_str(&page[root..head]);
            out.push_str("<style>");
            out.push_str(SHELL_CSS);
            out.push_str("</style>");
            out.push_str(&page[head..body]);
            // Only the chrome goes into the document. The page itself is what the frame loads from
            // the clean route; keeping its markup here would paint it twice, around and inside.
            out.push_str(shell);
            out.push_str("<main id=\"preview-shell-status\"></main></body></html>");
        }
        // No document structure to inject into: keep the page, prepend the shell.
        _ => {
            out.push_str(shell);
            out.push_str(page);
        }
    }
    out
}

pub static INSPECT_JS: &str = include_str!("inspect.js");

/// Injected into every reviewed document (app and prototype): a click inside a frame is invisible to
/// the shell, so the picker runs here and posts the selection to the shell with `postMessage`.
pub const PICKER_JS: &str = r#"
(() => {
  if (globalThis.__previewPicker) return;
  globalThis.__previewPicker = true;
  // Picking is on by default: the frame is the review surface, and the shell's chrome never covers
  // the part of the page a reviewer can see. The shell can still stand the frame down (popups).
  let picking = true;
  addEventListener('message', (event) => {
    if (event.origin === location.origin && event.data && event.data.type === 'preview-pick-mode') {
      picking = event.data.on === true;
      document.documentElement.dataset.previewPick = picking ? 'on' : '';
    }
  });
  document.addEventListener('click', (event) => {
    if (!picking) return;
    const el = event.target.closest('[id], [data-proto]');
    if (!el) return;
    event.preventDefault();
    event.stopPropagation();
    const own = el.id && !el.id.startsWith('preview-') ? el.id : '';
    parent.postMessage({ type: 'preview-pick', id: own, proto: el.dataset.proto || '' }, location.origin);
  }, true);
})();
"#;

/// Injected into reviewed documents while Inspect is open: picking a `data-proto` component also
/// selects its prototype counterpart, so a click on either display lands on the same comment key.
pub const PAIR_PICKER_JS: &str = r#"
(() => {
  if (globalThis.__previewPairPicker) return;
  globalThis.__previewPairPicker = true;
  document.addEventListener('click', (event) => {
    if (document.documentElement.dataset.previewPick !== 'on') return;
    const hit = event.target.closest('[data-proto]');
    if (!hit) return;
    const twins = [...document.querySelectorAll('[data-proto]')].filter(
      (el) => el.dataset.proto === hit.dataset.proto && el.offsetParent !== null,
    );
    const id = twins.map((el) => el.id).find(Boolean) ?? '';
    parent.postMessage({ type: 'preview-pick', id, proto: hit.dataset.proto }, location.origin);
  }, true);
})();
"#;

/// Adds the picker to a reviewed document, before `</body>`.
pub fn with_picker(html: String) -> String {
    let tag = format!(
        "<style>[data-preview-pick] #main-content *,[data-preview-pick] [data-proto]{{cursor:crosshair}}</style>\
         <script>{PICKER_JS}</script><script>{PAIR_PICKER_JS}</script>"
    );
    match html.rfind("</body>") {
        Some(index) => format!("{}{tag}{}", &html[..index], &html[index..]),
        None => format!("{html}{tag}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;

    fn temp_html_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("proto-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("index.html"),
            "<h1 id=\"home-hero\">prototype</h1>",
        )
        .unwrap();
        dir
    }

    fn config(dir: &std::path::Path, pocketbase_url: &str) -> PreviewConfig {
        PreviewConfig {
            html_dirs: vec![dir.into()],
            pocketbase_url: pocketbase_url.into(),
            pocketbase_token: Some("secret-token".into()),
        }
    }

    async fn call(
        app: Router,
        uri: &str,
        headers: &[(&str, &str)],
        body: Option<&str>,
    ) -> (StatusCode, String) {
        let mut builder =
            Request::builder()
                .uri(uri)
                .method(if body.is_some() { "POST" } else { "GET" });
        for (k, v) in headers {
            builder = builder.header(*k, *v);
        }
        let request = builder
            .body(Body::from(body.unwrap_or("").to_string()))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn serves_a_whitelisted_prototype() {
        let dir = temp_html_dir("serve");
        let (status, body) = call(
            router(config(&dir, "http://127.0.0.1:1")),
            "/__preview/prototype/index",
            &[],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("prototype"));
    }

    #[tokio::test]
    async fn the_first_directory_with_the_prototype_wins() {
        let empty = temp_html_dir("probe-empty");
        let real = temp_html_dir("probe-real");
        let html = find_prototype(&[empty.clone(), real.clone()], "index").await;
        assert!(html.expect("found in the second dir").contains("prototype"));
        assert!(find_prototype(&[empty, real], "missing").await.is_none());
    }

    #[tokio::test]
    async fn rejects_traversal_and_unknown_names() {
        let dir = temp_html_dir("traversal");
        let app = router(config(&dir, "http://127.0.0.1:1"));
        for name in ["..%2F..%2Fetc%2Fpasswd", "Index", "missing"] {
            let (status, _) = call(
                app.clone(),
                &format!("/__preview/prototype/{name}"),
                &[],
                None,
            )
            .await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{name}");
        }
    }

    #[tokio::test]
    async fn creates_a_comment_with_the_element_id_and_keeps_the_token_server_side() {
        // PocketBase stand-in: records the request it receives and answers with a record.
        let seen: Arc<Mutex<Option<(String, Value)>>> = Arc::new(Mutex::new(None));
        let recorder = seen.clone();
        let pocketbase = Router::new().route(
            "/api/collections/prototype_comments/records",
            axum::routing::post(
                move |headers: axum::http::HeaderMap, Json(body): Json<Value>| {
                    let recorder = recorder.clone();
                    async move {
                        *recorder.lock().unwrap() = Some((
                            headers
                                .get("authorization")
                                .and_then(|v| v.to_str().ok())
                                .unwrap_or_default()
                                .to_string(),
                            body.clone(),
                        ));
                        (
                            StatusCode::OK,
                            Json(serde_json::json!({
                                "id": "rec1",
                                "view": body["view"],
                                "element_id": body["element_id"],
                                "proto_path": body["proto_path"],
                                "body": body["body"],
                                "status": body["status"],
                            })),
                        )
                    }
                },
            ),
        );
        // Listen on an ephemeral port so reqwest can reach the stand-in.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, pocketbase).await.unwrap() });

        let dir = temp_html_dir("comments");
        let payload = serde_json::json!({
            "view": "index",
            "element_id": "latest-films",
            "proto_path": "home.latest-films",
            "body": "  Posters too small on mobile.  "
        });
        let (status, body) = call(
            router(config(&dir, &format!("http://{addr}"))),
            "/__preview/comments",
            &[("content-type", "application/json")],
            Some(&payload.to_string()),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert!(body.contains("latest-films"));
        assert!(
            !body.contains("secret-token"),
            "token must never reach the browser"
        );

        let (auth, sent) = seen
            .lock()
            .unwrap()
            .clone()
            .expect("pocketbase was not called");
        assert_eq!(auth, "Bearer secret-token");
        assert_eq!(sent["element_id"], "latest-films");
        assert_eq!(sent["body"], "Posters too small on mobile.");
        assert_eq!(sent["status"], "open");
    }

    #[tokio::test]
    async fn rejects_an_empty_comment_before_calling_pocketbase() {
        let dir = temp_html_dir("empty");
        let payload = serde_json::json!({ "view": "index", "element_id": "home-hero", "proto_path": "home.hero", "body": "   " });
        let (status, _) = call(
            router(config(&dir, "http://127.0.0.1:1")),
            "/__preview/comments",
            &[("content-type", "application/json")],
            Some(&payload.to_string()),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn reports_missing_token_instead_of_calling_out() {
        let dir = temp_html_dir("notoken");
        let cfg = PreviewConfig {
            html_dirs: vec![dir],
            pocketbase_url: "http://127.0.0.1:1".into(),
            pocketbase_token: None,
        };
        let (status, _) = call(router(cfg), "/__preview/comments?view=index", &[], None).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[test]
    fn new_comments_carry_the_current_run_and_open_status() {
        let comment = NewComment {
            view: "index".into(),
            element_id: "follow-me".into(),
            proto_path: "footer.follow-me".into(),
            body: "  Add a Newsletter label.  ".into(),
        };
        let payload = record_payload(&comment);
        assert_eq!(payload["run"], shared::current_run());
        assert_eq!(payload["status"], "open");
        assert_eq!(payload["body"], "Add a Newsletter label.");
    }

    #[test]
    fn default_filter_hides_handled_and_archived_comments() {
        let filter = list_filter("index", "r001", "active");
        assert!(filter.starts_with("view = \"index\" && run = \"r001\""));
        for status in [
            "in_progress",
            "prototype_ready",
            "implemented",
            "validated",
            "wontfix",
            "archived",
        ] {
            assert!(
                filter.contains(&format!("status != \"{status}\"")),
                "{status}"
            );
        }
        assert!(!filter.contains("status != \"open\""));
    }

    #[test]
    fn all_scope_shows_validated_and_skipped_but_not_archived() {
        let filter = list_filter("index", "r001", "all");
        assert_eq!(
            filter,
            "view = \"index\" && run = \"r001\" && status != \"archived\""
        );
    }

    #[test]
    fn open_scope_spans_runs_but_never_shows_archived() {
        let filter = list_filter("index", "r001", "open");
        assert!(!filter.contains("run ="));
        assert!(filter.contains("status != \"archived\""));
    }

    #[test]
    fn every_status_has_the_expected_visibility_in_each_scope() {
        // (status, active, all, open)
        let expected = [
            ("open", Shown, Shown, Shown),
            ("in_progress", Hidden, Shown, Hidden),
            ("prototype_ready", Hidden, Shown, Hidden),
            ("implemented", Hidden, Shown, Hidden),
            ("validated", Hidden, Shown, Hidden),
            ("wontfix", Hidden, Shown, Hidden),
            ("archived", Hidden, Hidden, Hidden),
        ];
        for (status, active, all, open) in expected {
            assert_eq!(
                status_visibility("active", status),
                active,
                "active/{status}"
            );
            assert_eq!(status_visibility("all", status), all, "all/{status}");
            assert_eq!(status_visibility("open", status), open, "open/{status}");
        }
    }

    #[test]
    fn in_progress_and_implemented_are_listed_only_by_all_scope() {
        let active = list_filter("index", "r001", "active");
        let all = list_filter("index", "r001", "all");
        let open = list_filter("index", "r001", "open");
        for status in ["in_progress", "implemented"] {
            // active and open name the status in their hidden-set, so it is excluded there...
            let hidden = format!("status != \"{status}\"");
            assert!(active.contains(&hidden), "active/{status}");
            assert!(open.contains(&hidden), "open/{status}");
            // ...while all only excludes archived, so the status stays visible.
            assert!(!all.contains(&format!("\"{status}\"")), "all/{status}");
            assert_eq!(status_visibility("all", status), Shown, "all/{status}");
        }
    }

    #[tokio::test]
    async fn prototype_route_answers_a_head_request() {
        // The sidebar probes with HEAD before offering the prototype side.
        let dir = temp_html_dir("head");
        let request = Request::builder()
            .uri("/__preview/prototype/index")
            .method("HEAD")
            .body(Body::empty())
            .unwrap();
        let response = router(config(&dir, "http://127.0.0.1:1"))
            .oneshot(request)
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    /// `?path=` is reflected into a script tag: a path holding `</script>` must not close it.
    #[test]
    fn the_frame_notice_cannot_close_its_script() {
        let notice = frame_notice("/?x=</script><img src=x onerror=alert(1)>");
        assert!(!notice.contains("</script><img"), "{notice}");
        assert!(notice.contains("\\u003c/script>"), "{notice}");
        assert!(frame_notice("/about").contains("path: \"/about\""));
    }

    #[test]
    fn urlencode_escapes_quotes_used_in_filters() {
        assert_eq!(urlencode(r#"view = "a-b""#), "view%20%3D%20%22a-b%22");
    }
}
