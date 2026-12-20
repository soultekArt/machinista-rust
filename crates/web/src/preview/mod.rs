//! Review tooling (compile-time `preview` feature only). This module owns what Dioxus does not:
//! the raw prototype route, the injected picker, and the review shell's data.
//!
//! The shell chrome itself is the `Shell` route in `preview_shell.rs`; the raw prototype is served
//! here so it stays the untouched file in `SPEC/html` (ADR 0003).

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use std::path::PathBuf;

pub mod comments;
pub mod edit;
pub mod native;
pub mod shell;

/// Prototypes live in `SPEC/html`; `SPEC_HTML_DIR` overrides it (a `:`-separated list is allowed).
pub const DEFAULT_SPEC_HTML_DIR: &str = "SPEC/html";

#[derive(Clone)]
pub struct PreviewConfig {
    pub html_dirs: Vec<PathBuf>,
    pub pocketbase_url: String,
    /// Read from the environment only: it never reaches the browser.
    pub pocketbase_token: Option<String>,
    /// The native read-only library server the preview app proxies.
    pub serve_url: String,
}

impl PreviewConfig {
    pub fn from_env() -> Self {
        let html_dirs = std::env::var("SPEC_HTML_DIR")
            .unwrap_or_else(|_| DEFAULT_SPEC_HTML_DIR.to_string())
            .split(':')
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from)
            .collect();
        let pocketbase_url =
            std::env::var("POCKETBASE_URL").unwrap_or_else(|_| "http://127.0.0.1:8090".to_string());
        // `dev-stack.sh` writes the token to `.pb_admin_token`; the env var wins when both exist.
        let pocketbase_token = std::env::var("POCKETBASE_ADMIN_TOKEN")
            .ok()
            .filter(|token| !token.is_empty())
            .or_else(|| std::fs::read_to_string(".pb_admin_token").ok())
            .map(|token| token.trim().to_string())
            .filter(|token| !token.is_empty());
        let serve_url = std::env::var("MACHINISTA_SERVE_URL")
            .ok()
            .filter(|url| !url.is_empty())
            .unwrap_or_else(|| "http://127.0.0.1:8081".to_string());
        Self {
            html_dirs,
            pocketbase_url,
            pocketbase_token,
            serve_url,
        }
    }
}

pub fn router() -> Router {
    router_with(PreviewConfig::from_env())
}

/// The router over an explicit config: the route tests hand it a mock PocketBase, prod reads env.
pub fn router_with(config: PreviewConfig) -> Router {
    use axum::routing::{patch, post};

    Router::new()
        .route(
            "/__preview/prototype/{name}",
            get(prototype).head(prototype),
        )
        .route("/probe", get(native::probe_page).head(native::probe_page))
        .route(
            "/library",
            get(native::library_page).head(native::library_page),
        )
        .route(
            "/api/{*path}",
            get(native::api_proxy).head(native::api_proxy),
        )
        .route("/__preview/inspect.js", get(inspect_js))
        // The picker, injected by the shell into the frame document. It is not part of the app's own
        // markup: an extra node in the hydrated tree desyncs Dioxus's event handlers.
        .route("/__preview/picker.js", get(picker_js))
        .route("/__preview/run", get(comments::current_run))
        .route("/__preview/content", get(edit::list).post(edit::save))
        .route("/__preview/content/reset", post(edit::reset))
        .route("/__preview/media", post(edit::media))
        .route(
            "/__preview/comments",
            get(comments::list_comments).post(comments::create_comment),
        )
        .route("/__preview/comments/{id}", patch(comments::update_comment))
        .route(
            "/__preview/comments/{id}/archive",
            post(comments::archive_comment),
        )
        .with_state(config)
}

/// Only `[a-z0-9_-]` names reach the filesystem, so traversal is impossible.
pub fn is_safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// The first `<dir>/<name>.html` that exists among the configured prototype folders.
pub async fn find_prototype(dirs: &[PathBuf], name: &str) -> Option<String> {
    for dir in dirs {
        let path = dir.join(format!("{name}.html"));
        if let Ok(html) = tokio::fs::read_to_string(&path).await {
            return Some(html);
        }
    }
    None
}

/// The raw prototype, with the picker and one shell notice. `?path=` is the page the shell returns
/// to while the prototype is showing, because the review bar is that page's (its view is the
/// prototype's name, not its route).
async fn prototype(
    Query(query): Query<std::collections::HashMap<String, String>>,
    State(cfg): State<PreviewConfig>,
    Path(name): Path<String>,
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

pub static INSPECT_JS: &str = include_str!("inspect.js");

/// The inspect script's URL. It is loaded on every page, so a change to it must not be served from
/// a browser cache: the content hash changes the URL with the content.
// The review shell (preview_shell) is its only caller.
pub fn inspect_js_src() -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in INSPECT_JS.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("/__preview/inspect.js?v={hash:016x}")
}

async fn picker_js() -> Response {
    (
        [
            ("content-type", "text/javascript; charset=utf-8"),
            ("cache-control", "no-cache"),
        ],
        PICKER_JS,
    )
        .into_response()
}

async fn inspect_js() -> Response {
    (
        [
            ("content-type", "text/javascript; charset=utf-8"),
            // The URL carries a content hash, so this is safe to cache forever.
            ("cache-control", "public, max-age=31536000, immutable"),
        ],
        INSPECT_JS,
    )
        .into_response()
}

/// Injected into every reviewed document (app and prototype): a click inside a frame is invisible to
/// the shell, so the picker runs here and posts the selection to the shell with `postMessage`.
pub const PICKER_JS: &str = include_str!("picker.js");

pub fn with_picker(html: String) -> String {
    let mut out = String::with_capacity(html.len() + PICKER_JS.len() + 200);
    let injection = format!(
        "<style>[data-preview-pick=\"on\"] #main-content *,[data-preview-pick=\"on\"] [data-proto]{{cursor:crosshair}}</style>\
         <script>{PICKER_JS}</script>"
    );
    match html.rfind("</body>") {
        Some(at) => {
            out.push_str(&html[..at]);
            out.push_str(&injection);
            out.push_str(&html[at..]);
        }
        None => {
            out.push_str(&html);
            out.push_str(&injection);
        }
    }
    out
}
