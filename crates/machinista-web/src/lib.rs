//! The native read-only library HTTP server and translated page (ticket 0159).
//!
//! The crate depends on `machinista-core` only; it never uses the Dioxus review harness.
//! All filesystem access is descriptor-relative with `O_NOFOLLOW`, read-only, loopback-only
//! at the CLI, and every JSON response carries `Cache-Control: no-store`.

use std::ffi::CString;
use std::fs::File;
use std::io::Read;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::header::{
    ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE,
    RANGE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use machinista_core::{
    Library, LibraryError, PresetDocument, PresetKind, ProjectDocument, SoundLink, safe_relative,
};
use serde::Deserialize;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;

pub mod page;

/// Why the server could not bind or run.
#[derive(Debug, thiserror::Error)]
pub enum WebError {
    /// Socket bind or accept failure.
    #[error("server error: {0}")]
    Io(#[from] std::io::Error),
    /// The request was invalid.
    #[error("invalid request: {0}")]
    BadRequest(String),
}

/// Shared read-only server state.
#[derive(Clone)]
pub struct WebState {
    library: Arc<Library>,
}

impl WebState {
    /// Wrap a library root.
    pub fn new(library: Library) -> WebState {
        WebState {
            library: Arc::new(library),
        }
    }

    /// The library root.
    pub fn library(&self) -> &Library {
        &self.library
    }
}

/// The read-only router over one library root.
pub fn router(library: Library) -> Router {
    Router::new()
        .route("/", get(page))
        .route("/static/{*path}", get(asset))
        .route("/api/sources", get(api_sources))
        .route("/api/list", get(api_list))
        .route("/api/file", get(api_file))
        .route("/api/projects", get(api_projects))
        .route("/api/projects/file", get(api_project_file))
        .route("/api/presets", get(api_presets))
        .route("/api/presets/file", get(api_preset_file))
        .fallback(not_found)
        .with_state(WebState::new(library))
}

/// Bind a loopback listener and serve the router until `shutdown` resolves.
pub async fn serve(
    listener: tokio::net::TcpListener,
    library: Library,
    shutdown: impl std::future::Future<Output = ()> + Send + 'static,
) -> Result<(), WebError> {
    axum::serve(listener, router(library))
        .with_graceful_shutdown(shutdown)
        .await?;
    Ok(())
}

/// Resolve the bind address; only loopback addresses are allowed in Milestone 2.
pub fn bind_addr(bind: &str, port: u16) -> Result<std::net::SocketAddr, WebError> {
    let ip: std::net::IpAddr = bind
        .parse()
        .map_err(|_| WebError::BadRequest(format!("`{bind}` is not an IP address")))?;
    if !ip.is_loopback() {
        return Err(WebError::BadRequest(format!(
            "machinista serve is loopback-only in Milestone 2; `{bind}` is not a loopback address (use 127.0.0.1 or ::1; LAN auth is Milestone 4)"
        )));
    }
    Ok(std::net::SocketAddr::new(ip, port))
}

const INDEX_CSP: &str = "default-src 'self'; style-src 'self'; script-src 'self'; img-src 'self' data:; media-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'";

async fn page(State(state): State<WebState>) -> Response {
    let html = page::render_page();
    let mut response = Html(html).into_response();
    let headers = response.headers_mut();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    if let Ok(value) = HeaderValue::from_str(INDEX_CSP) {
        headers.insert("content-security-policy", value);
    }
    let _ = state;
    response
}

fn asset_bytes(path: &str) -> Option<(&'static str, &'static [u8])> {
    Some(match path {
        "tailwind.css" => (
            "text/css; charset=utf-8",
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../SPEC/assets/tailwind.css"
            )),
        ),
        "motion.css" => (
            "text/css; charset=utf-8",
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../SPEC/assets/motion.css"
            )),
        ),
        "library.js" => (
            "text/javascript; charset=utf-8",
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../SPEC/assets/library.js"
            )),
        ),
        "icons/favicon.svg" => (
            "image/svg+xml",
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../SPEC/assets/icons/favicon.svg"
            )),
        ),
        _ => return None,
    })
}

async fn asset(AxumPath(path): AxumPath<String>) -> Response {
    let clean = path.trim_start_matches('/');
    match asset_bytes(clean) {
        Some((content_type, bytes)) => {
            let mut response = Response::new(Body::from(bytes));
            *response.status_mut() = StatusCode::OK;
            let headers = response.headers_mut();
            headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
            headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
            headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
            response
        }
        None => not_found().await,
    }
}

struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> ApiError {
        ApiError {
            status,
            message: message.into(),
        }
    }
    fn bad(message: impl Into<String>) -> ApiError {
        ApiError::new(StatusCode::BAD_REQUEST, message)
    }
    fn not_found() -> ApiError {
        ApiError::new(StatusCode::NOT_FOUND, "not found")
    }
    fn forbidden() -> ApiError {
        ApiError::new(StatusCode::FORBIDDEN, "invalid library path")
    }
    fn too_large_or_range() -> ApiError {
        ApiError::new(StatusCode::RANGE_NOT_SATISFIABLE, "range not satisfiable")
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        json_response(self.status, json!({ "error": self.message }))
    }
}

fn json_response(status: StatusCode, value: serde_json::Value) -> Response {
    let mut response = Json(value).into_response();
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    response
}

async fn not_found() -> Response {
    json_response(StatusCode::NOT_FOUND, json!({ "error": "not found" }))
}

fn open_root_dir(path: &Path) -> Result<File, std::io::Error> {
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)
}

fn openat_file(dir: &File, part: &str, directory: bool) -> Result<File, std::io::Error> {
    let name = CString::new(part).map_err(|_| std::io::Error::from_raw_os_error(libc::EINVAL))?;
    let flags = libc::O_RDONLY
        | libc::O_NOFOLLOW
        | libc::O_CLOEXEC
        | if directory { libc::O_DIRECTORY } else { 0 };
    // SAFETY: `dir.as_raw_fd()` is a valid open descriptor and `name` is a NUL-terminated
    // single path component.
    let fd = unsafe { libc::openat(dir.as_raw_fd(), name.as_ptr(), flags, 0) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: `fd` was just returned by openat and is owned by this guard.
    Ok(unsafe { File::from_raw_fd(fd) })
}

fn open_dir_chain(root: &Path, parts: &[String]) -> Result<File, ApiError> {
    let mut current = open_root_dir(root).map_err(map_open_err)?;
    for part in parts {
        current = openat_file(&current, part, true).map_err(map_open_err)?;
    }
    Ok(current)
}

fn open_file_chain(root: &Path, parts: &[String]) -> Result<(File, std::fs::Metadata), ApiError> {
    if parts.is_empty() {
        return Err(ApiError::forbidden());
    }
    let (dirs, last) = parts.split_at(parts.len() - 1);
    let dir = if dirs.is_empty() {
        open_root_dir(root).map_err(map_open_err)?
    } else {
        open_dir_chain(root, dirs)?
    };
    let file = openat_file(&dir, &last[0], false).map_err(map_open_err)?;
    let metadata = file.metadata().map_err(map_open_err)?;
    if !metadata.is_file() {
        return Err(ApiError::not_found());
    }
    Ok((file, metadata))
}

fn map_open_err(error: std::io::Error) -> ApiError {
    match error.raw_os_error() {
        Some(libc::ENOENT) | Some(libc::ENOTDIR) => ApiError::not_found(),
        Some(libc::ELOOP) | Some(libc::EINVAL) => ApiError::forbidden(),
        Some(libc::EACCES) | Some(libc::EPERM) => {
            ApiError::new(StatusCode::FORBIDDEN, "not readable")
        }
        _ => ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "library error"),
    }
}

#[derive(Debug, Deserialize)]
struct ListQuery {
    source: Option<String>,
    path: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FileQuery {
    path: String,
    download: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ProjectFileQuery {
    id: String,
    format: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PresetQuery {
    kind: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PresetFileQuery {
    id: String,
}

async fn api_sources(State(state): State<WebState>) -> Response {
    let rows: Vec<_> = state
        .library()
        .sources()
        .into_iter()
        .map(|source| {
            json!({
                "id": source.id,
                "name": source.name,
                "read_only": source.read_only,
                "writable": false
            })
        })
        .collect();
    json_response(StatusCode::OK, json!({ "sources": rows }))
}

async fn api_list(
    State(state): State<WebState>,
    Query(query): Query<ListQuery>,
) -> Result<Response, ApiError> {
    if query.source.as_deref().unwrap_or("sd") != "sd" {
        return Err(ApiError::bad("unknown source"));
    }
    let relative = query.path.unwrap_or_default();
    let parts = safe_relative(&relative).map_err(|_| ApiError::forbidden())?;
    let samples_root = state.library().samples_dir();
    if parts.is_empty() {
        match open_root_dir(&samples_root) {
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(json_response(
                    StatusCode::OK,
                    json!({ "source": "sd", "path": "", "entries": [], "count": 0, "writable": false }),
                ));
            }
            Err(error) => return Err(map_open_err(error)),
        }
    } else {
        let dir = match open_dir_chain(&samples_root, &parts) {
            Ok(dir) => dir,
            Err(ApiError {
                status: StatusCode::NOT_FOUND,
                ..
            }) => {
                return Ok(json_response(
                    StatusCode::OK,
                    json!({ "source": "sd", "path": relative, "entries": [], "count": 0, "writable": false }),
                ));
            }
            Err(error) => return Err(error),
        };
        let _ = dir;
    }
    let entries = match state.library().list_samples(&relative) {
        Ok(entries) => entries,
        Err(LibraryError::Path(_)) => return Err(ApiError::forbidden()),
        Err(LibraryError::Io { .. }) => {
            return Err(ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "cannot read folder",
            ));
        }
    };
    Ok(json_response(
        StatusCode::OK,
        json!({
            "source": "sd",
            "path": relative,
            "count": entries.len(),
            "writable": false,
            "entries": entries,
        }),
    ))
}

fn content_type_for(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".wav") {
        Some("audio/wav")
    } else if lower.ends_with(".mp3") {
        Some("audio/mpeg")
    } else {
        None
    }
}

fn parse_range(value: &str, len: u64) -> Result<(u64, u64), ApiError> {
    let Some(rest) = value.strip_prefix("bytes=") else {
        return Err(ApiError::too_large_or_range());
    };
    if rest.contains(',') {
        return Err(ApiError::too_large_or_range());
    }
    let Some((start_text, end_text)) = rest.split_once('-') else {
        return Err(ApiError::too_large_or_range());
    };
    let (start, end) = if start_text.is_empty() {
        let suffix: u64 = end_text
            .trim()
            .parse()
            .map_err(|_| ApiError::too_large_or_range())?;
        if suffix == 0 || len == 0 {
            return Err(ApiError::too_large_or_range());
        }
        (len.saturating_sub(suffix.min(len)), len.saturating_sub(1))
    } else {
        let start: u64 = start_text
            .trim()
            .parse()
            .map_err(|_| ApiError::too_large_or_range())?;
        let end = if end_text.trim().is_empty() {
            len.saturating_sub(1)
        } else {
            end_text
                .trim()
                .parse::<u64>()
                .map_err(|_| ApiError::too_large_or_range())?
                .min(len.saturating_sub(1))
        };
        if len == 0 || start >= len || start > end {
            return Err(ApiError::too_large_or_range());
        }
        (start, end)
    };
    Ok((start, end))
}

fn safe_header_filename(name: &str) -> String {
    name.chars()
        .map(|character| {
            if character == '"' || character == '\\' || character.is_control() {
                '_'
            } else {
                character
            }
        })
        .collect()
}

async fn api_file(
    State(state): State<WebState>,
    Query(query): Query<FileQuery>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let parts = safe_relative(&query.path).map_err(|_| ApiError::forbidden())?;
    if parts.is_empty() {
        return Err(ApiError::not_found());
    }
    let name = parts.last().cloned().unwrap_or_default();
    let content_type = content_type_for(&name).ok_or_else(ApiError::not_found)?;
    let (file, metadata) = open_file_chain(&state.library().samples_dir(), &parts)?;
    let len = metadata.len();
    let range_header = headers.get(RANGE).and_then(|value| value.to_str().ok());
    let range = match range_header {
        Some(value) => Some(parse_range(value, len)?),
        None => None,
    };
    let (start, end, status, content_range) = match range {
        Some((start, end)) => (
            start,
            end,
            StatusCode::PARTIAL_CONTENT,
            Some(format!("bytes {start}-{end}/{len}")),
        ),
        None => (0, len.saturating_sub(1), StatusCode::OK, None),
    };
    let count = if len == 0 { 0 } else { end - start + 1 };
    let mut async_file = tokio::fs::File::from_std(file);
    if start > 0 {
        async_file
            .seek(std::io::SeekFrom::Start(start))
            .await
            .map_err(|_| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "cannot read sample"))?;
    }
    let stream = ReaderStream::new(async_file.take(count));
    let body = Body::from_stream(stream);
    let mut response = Response::new(body);
    *response.status_mut() = status;
    let out_headers = response.headers_mut();
    out_headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    out_headers.insert(ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    out_headers.insert(CONTENT_LENGTH, HeaderValue::from(count));
    if let Some(value) = content_range
        && let Ok(value) = HeaderValue::from_str(&value)
    {
        out_headers.insert(CONTENT_RANGE, value);
    }
    out_headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    out_headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    if query.download.is_some() {
        let disposition = format!("attachment; filename=\"{}\"", safe_header_filename(&name));
        if let Ok(value) = HeaderValue::from_str(&disposition) {
            out_headers.insert(CONTENT_DISPOSITION, value);
        }
    }
    Ok(response)
}

fn valid_project_id(id: &str) -> bool {
    if id == "current.json" {
        return true;
    }
    let Some(stem) = id
        .strip_prefix("PROJECT-")
        .and_then(|value| value.strip_suffix(".json"))
    else {
        return false;
    };
    stem.len() == 4 && stem.chars().all(|character| character.is_ascii_digit())
}

async fn api_projects(State(state): State<WebState>) -> Response {
    let dir = state.library().projects_dir();
    let mut rows = Vec::new();
    if open_root_dir(&dir).is_ok() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => {
                return json_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    json!({ "error": "cannot read projects" }),
                );
            }
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !valid_project_id(&name) {
                continue;
            }
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                continue;
            }
            let Ok((file, metadata)) = open_file_chain(
                state.library().root(),
                &["projects".to_owned(), name.clone()],
            ) else {
                continue;
            };
            let mut file = file;
            let mut text = String::new();
            if file.read_to_string(&mut text).is_err() {
                continue;
            }
            let Ok(project) = ProjectDocument::from_json(&text, "project") else {
                continue;
            };
            let modified = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| duration.as_secs() as i64)
                .unwrap_or(0);
            rows.push(json!({
                "id": name,
                "name": project.name,
                "current": name == "current.json",
                "size": metadata.len(),
                "modified": modified,
            }));
        }
    }
    rows.sort_by(|a, b| {
        let ac = a["current"].as_bool().unwrap_or(false);
        let bc = b["current"].as_bool().unwrap_or(false);
        (!ac, a["id"].as_str().unwrap_or("").to_ascii_lowercase())
            .cmp(&(!bc, b["id"].as_str().unwrap_or("").to_ascii_lowercase()))
    });
    json_response(StatusCode::OK, json!({ "projects": rows }))
}

async fn api_project_file(
    State(state): State<WebState>,
    Query(query): Query<ProjectFileQuery>,
) -> Result<Response, ApiError> {
    let id = query.id.trim();
    if !valid_project_id(id) {
        return Err(ApiError::bad("invalid project id"));
    }
    if let Some(format) = query.format.as_deref()
        && format != "json"
    {
        return Err(ApiError::bad("unsupported format"));
    }
    let (mut file, _metadata) = open_file_chain(
        state.library().root(),
        &["projects".to_owned(), id.to_owned()],
    )?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|_| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "cannot read project"))?;
    let text = std::str::from_utf8(&bytes).map_err(|_| ApiError::bad("invalid project"))?;
    let project = ProjectDocument::from_json(text, "project")
        .map_err(|_| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid project"))?;
    let mut response = Response::new(Body::from(bytes));
    *response.status_mut() = StatusCode::OK;
    let headers = response.headers_mut();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    let filename = format!("{}.json", safe_header_filename(&project.name));
    if let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
        headers.insert(CONTENT_DISPOSITION, value);
    }
    Ok(response)
}

async fn api_presets(
    State(state): State<WebState>,
    Query(query): Query<PresetQuery>,
) -> Result<Response, ApiError> {
    let kind_filter = query.kind.as_deref().unwrap_or("all").to_ascii_lowercase();
    if !matches!(
        kind_filter.as_str(),
        "all" | "" | "sound" | "sounds" | "group" | "groups"
    ) {
        return Err(ApiError::bad("unknown preset kind"));
    }
    // Guard the preset container paths themselves against symlink escapes.
    let sounds_safe = open_dir_chain(
        state.library().root(),
        &["presets".to_owned(), "Sounds".to_owned()],
    )
    .is_ok();
    let groups_safe = open_dir_chain(
        state.library().root(),
        &["presets".to_owned(), "Groups".to_owned()],
    )
    .is_ok();
    let mut rows = Vec::new();
    for entry in state.library().list_presets() {
        if let Some(kind) = kind_filter_kind(kind_filter.as_str())
            && entry.kind != kind
        {
            continue;
        }
        if (entry.kind == PresetKind::Sound && !sounds_safe)
            || (entry.kind == PresetKind::Group && !groups_safe)
        {
            continue;
        }
        let relative = entry
            .path
            .strip_prefix(state.library().root())
            .map(|path| path.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        if relative.is_empty() || safe_relative(&relative).is_err() {
            continue;
        }
        let name = if entry.valid {
            if entry.path.file_name().and_then(|name| name.to_str()) == Some("Preset.json") {
                entry.detail.clone()
            } else {
                entry.name.clone()
            }
        } else {
            entry.name.clone()
        };
        rows.push(json!({
            "kind": entry.kind.as_str(),
            "name": name,
            "id": relative,
            "valid": entry.valid,
            "size": entry.size,
        }));
    }
    rows.sort_by(|a, b| {
        (
            a["kind"].as_str().unwrap_or(""),
            a["name"].as_str().unwrap_or("").to_ascii_lowercase(),
            a["id"].as_str().unwrap_or(""),
        )
            .cmp(&(
                b["kind"].as_str().unwrap_or(""),
                b["name"].as_str().unwrap_or("").to_ascii_lowercase(),
                b["id"].as_str().unwrap_or(""),
            ))
    });
    Ok(json_response(StatusCode::OK, json!({ "presets": rows })))
}

fn kind_filter_kind(value: &str) -> Option<PresetKind> {
    match value {
        "sound" | "sounds" => Some(PresetKind::Sound),
        "group" | "groups" => Some(PresetKind::Group),
        _ => None,
    }
}

async fn api_preset_file(
    State(state): State<WebState>,
    Query(query): Query<PresetFileQuery>,
) -> Result<Response, ApiError> {
    let parts = safe_relative(&query.id).map_err(|_| ApiError::forbidden())?;
    if parts.len() < 3 || parts[0] != "presets" || !matches!(parts[1].as_str(), "Sounds" | "Groups")
    {
        return Err(ApiError::forbidden());
    }
    let last = parts.last().cloned().unwrap_or_default();
    let is_preset = last == "Preset.json";
    let is_sound = last.to_ascii_lowercase().ends_with(".sound");
    if !is_preset && !is_sound {
        return Err(ApiError::forbidden());
    }
    if is_preset && parts.len() != 4 {
        return Err(ApiError::forbidden());
    }
    if is_sound && parts.len() != 3 {
        return Err(ApiError::forbidden());
    }
    let (mut file, _metadata) = open_file_chain(state.library().root(), &parts)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|_| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "cannot read preset"))?;
    let text = std::str::from_utf8(&bytes).map_err(|_| ApiError::bad("invalid preset"))?;
    let display_name = if is_preset {
        let preset = PresetDocument::from_json(text)
            .map_err(|_| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid preset"))?;
        format!("{}.json", safe_header_filename(&preset.name))
    } else {
        let _ = SoundLink::from_json(text)
            .map_err(|_| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid preset"))?;
        safe_header_filename(&last)
    };
    let mut response = Response::new(Body::from(bytes));
    *response.status_mut() = StatusCode::OK;
    let headers = response.headers_mut();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    if let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{display_name}\"")) {
        headers.insert(CONTENT_DISPOSITION, value);
    }
    Ok(response)
}
