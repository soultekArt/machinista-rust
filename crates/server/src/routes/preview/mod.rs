//! Review tooling: prototype viewer and inspect sidebar. Only compiled with `preview`.

use axum::{
    extract::Request,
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

async fn prototype(
    State(cfg): State<PreviewConfig>,
    axum::extract::Path(name): axum::extract::Path<String>,
) -> Response {
    if !is_safe_name(&name) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match find_prototype(&cfg.html_dirs, &name).await {
        Some(html) => Html(html).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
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

async fn call(cfg: &PreviewConfig, call: PocketBaseCall) -> Result<Value, Box<Response>> {
    let token = cfg.pocketbase_token.as_deref().ok_or_else(|| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            "POCKETBASE_ADMIN_TOKEN is not set",
        )
            .into_response()
    })?;

    let mut request = reqwest::Client::new()
        .request(
            call.method,
            format!(
                "{}/api/collections/{COLLECTION}/records{}",
                cfg.pocketbase_url, call.path
            ),
        )
        .bearer_auth(token);
    if let Some(body) = call.body {
        request = request.json(&body);
    }
    let response = request.send().await;
    let failed = |response: Response| Err(Box::new(response));
    match response {
        Ok(r) if r.status().is_success() => match r.json().await {
            Ok(value) => Ok(value),
            Err(_) => Err(Box::new(StatusCode::BAD_GATEWAY.into_response())),
        },
        Ok(r) => failed(
            (
                StatusCode::BAD_GATEWAY,
                format!("PocketBase returned {}", r.status()),
            )
                .into_response(),
        ),
        Err(_) => failed(StatusCode::BAD_GATEWAY.into_response()),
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

/// Top bar shown above every page in preview mode.
pub fn bar_markup(view: &str) -> Markup {
    html! {
        div id="preview-bar" class="sticky top-0 z-50 flex items-center justify-between gap-4 px-4 py-2 bg-brut-secondary text-brut-canvas font-mono text-xs uppercase tracking-widest" {
            span { "Preview mode" }
            div class="flex gap-2" {
                // Reads the prototype next to the view being implemented, same assets, same width.
                button type="button" data-preview-action="compare" aria-expanded="false"
                       class="border-2 border-brut-canvas px-3 py-1 hover:bg-brut-canvas hover:text-brut-secondary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-canvas" { "Compare" }
                button type="button" data-preview-action="inspect" aria-expanded="false"
                       class="border-2 border-brut-canvas px-3 py-1 hover:bg-brut-canvas hover:text-brut-secondary focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-canvas" { "Inspect" }
            }
        }
        // Side-by-side review: raw SPEC/html in a sandboxed frame, the implemented view underneath.
        // The frame keeps the prototype's own scripts (Tailwind/HTMX CDN) away from the app.
        div id="preview-compare" data-view=(view) class="fixed top-10 left-0 right-0 z-40 h-[calc(100vh-2.5rem)] hidden flex-col bg-brut-canvas" {
            p class="shrink-0 px-4 py-1 font-mono text-xs uppercase tracking-widest text-brut-muted" { "Prototype (SPEC/html)" }
            iframe id="preview-prototype" title="HTML prototype" data-view=(view) sandbox="allow-scripts allow-same-origin allow-forms" src="about:blank" class="h-1/2 w-full bg-white border-0" {}
            p class="shrink-0 px-4 py-1 font-mono text-xs uppercase tracking-widest text-brut-muted" { "Implemented view" }
            iframe id="preview-implemented" title="Implemented view" src="about:blank" class="h-1/2 w-full bg-white border-0" {}
        }
        aside id="preview-inspect" data-view=(view) aria-label="Review comments"
               class="fixed top-10 right-0 z-40 h-[calc(100vh-2.5rem)] w-full max-w-md overflow-y-auto bg-brut-surface border-l-2 border-brut-border p-4 font-sans text-sm text-brut-text hidden" {}
        script src="/__preview/inspect.js" defer {}
    }
}

pub fn is_preview_request(req: &Request) -> bool {
    req.extensions().get::<PreviewRequest>().is_some()
}

/// Marker inserted by the router when the server runs in preview mode.
#[derive(Clone, Copy)]
pub struct PreviewRequest;

pub static INSPECT_JS: &str = include_str!("inspect.js");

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

    #[test]
    fn urlencode_escapes_quotes_used_in_filters() {
        assert_eq!(urlencode(r#"view = "a-b""#), "view%20%3D%20%22a-b%22");
    }
}
