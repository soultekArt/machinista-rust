pub mod about;
pub mod dashboard;
pub mod home;

use axum::{
    extract::Request,
    http::header,
    response::{Html, IntoResponse},
    routing::get,
    Router,
};
use tower_http::{services::ServeDir, trace::TraceLayer};

#[cfg(feature = "preview")]
pub mod preview;

/// Prototypes live in `SPEC/html`; `SPEC_HTML_DIR` overrides it (a `:`-separated list is allowed).
#[cfg(feature = "preview")]
pub const DEFAULT_SPEC_HTML_DIR: &str = "SPEC/html";

/// Router as `main` builds it: prototype directory from `SPEC_HTML_DIR`.
#[cfg(feature = "preview")]
pub fn create_router() -> Router {
    let dirs: Vec<String> = preview::PreviewConfig::from_env()
        .html_dirs
        .iter()
        .map(|dir| dir.to_string_lossy().into_owned())
        .collect();
    build(&dirs.join(":"))
}

#[cfg(not(feature = "preview"))]
pub fn create_router() -> Router {
    build()
}

/// Prod router: no review tooling compiled in, nothing to configure.
#[cfg(not(feature = "preview"))]
pub fn build() -> Router {
    base()
}

#[cfg(feature = "preview")]
pub fn build(spec_html_dir: &str) -> Router {
    use axum::middleware::from_fn;
    let config = preview::PreviewConfig {
        html_dirs: spec_html_dir.split(':').map(Into::into).collect(),
        ..preview::PreviewConfig::from_env()
    };
    base()
        .merge(preview::router(config))
        .layer(from_fn(mark_preview))
}

/// Prod: the pages are the whole response, nothing wraps them.
#[cfg(not(feature = "preview"))]
fn base() -> Router {
    Router::new()
        .route("/", get(home::home_handler))
        .route("/about", get(about::about_handler))
        .route("/dashboard", get(dashboard::dashboard_handler))
        .route("/__health", get(crate::health))
        .nest_service("/assets", ServeDir::new("SPEC/assets"))
        .layer(TraceLayer::new_for_http())
}

/// Preview: the same handlers, wrapped by the review shell, so every response a browser navigates
/// to carries the bar and the frame around the page. The page itself stays chrome-free, which is
/// what keeps the frame identical to the prototype frame.
#[cfg(feature = "preview")]
fn base() -> Router {
    use axum::extract::Request;

    /// The frame's document: the page, plus the picker that reports selections to the shell.
    async fn frame_page(inner: axum::response::Response) -> axum::response::Response {
        preview::add_picker(inner).await
    }

    async fn home(req: Request) -> axum::response::Response {
        if is_frame(&req) {
            return frame_page(home::home_handler(req).await.into_response()).await;
        }
        let uri = req.uri().clone();
        let inner = home::home_handler(req).await.into_response();
        preview::wrap_page(&uri, home::PROTOTYPE_NAME, inner).await
    }

    async fn about(req: Request) -> axum::response::Response {
        if is_frame(&req) {
            return frame_page(about::about_handler(req).await.into_response()).await;
        }
        let uri = req.uri().clone();
        let inner = about::about_handler(req).await.into_response();
        preview::wrap_page(&uri, about::PROTOTYPE_NAME, inner).await
    }

    async fn dashboard(req: Request) -> axum::response::Response {
        if is_frame(&req) {
            return frame_page(dashboard::dashboard_handler(req).await.into_response()).await;
        }
        let uri = req.uri().clone();
        let inner = dashboard::dashboard_handler(req).await.into_response();
        preview::wrap_page(&uri, dashboard::PROTOTYPE_NAME, inner).await
    }

    Router::new()
        // The shell wraps each page, so the bar lives here and never inside the page document.
        .route("/", get(home))
        .route("/about", get(about))
        .route("/dashboard", get(dashboard))
        .route("/__health", get(crate::health))
        .nest_service("/assets", ServeDir::new("SPEC/assets"))
        .layer(TraceLayer::new_for_http())
}

#[cfg(feature = "preview")]
async fn mark_preview(
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    req.extensions_mut().insert(preview::PreviewRequest);
    next.run(req).await
}

/// The app document an iframe loads: the requested page when the app has it, else `/`. Unknown
/// paths fall back to `/`; the shell then shows the app's own 404 inside the frame.
#[cfg(feature = "preview")]
pub fn frame_path(uri: &axum::http::Uri) -> String {
    match uri.path() {
        "/" | "/about" | "/dashboard" => uri.path().to_string(),
        _ => "/".to_string(),
    }
}

/// The shell's frame asks for the page without the shell: `?__preview_frame=1`.
pub const FRAME_PARAM: &str = "__preview_frame";

/// True when the request wants the page without the shell. Two ways in: the frame's own URL
/// (`?__preview_frame=1`), and a navigation inside that frame - the Home link drops the query, and
/// without this it would reload the shell inside itself, a bar inside a bar.
#[cfg(feature = "preview")]
pub fn is_frame(req: &Request) -> bool {
    let flagged = req.uri().query().is_some_and(|query| {
        query
            .split('&')
            .any(|pair| pair == format!("{FRAME_PARAM}=1"))
    });
    flagged || came_from_frame(req)
}

/// The referring document is this server's frame: a referer on this `Host`, carrying the frame flag.
/// The path is not compared with the request's, because an in-frame navigation is cross-path:
/// `/about` linking to `/` has a `/about?__preview_frame=1` referer. A foreign `Host` never matches.
#[cfg(feature = "preview")]
fn came_from_frame(req: &Request) -> bool {
    let host = req
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    let referer = req
        .headers()
        .get(header::REFERER)
        .and_then(|value| value.to_str().ok());
    let (Some(host), Some(referer)) = (host, referer) else {
        return false;
    };
    ["http", "https"].iter().any(|scheme| {
        let Ok(url) = reqwest::Url::parse(referer) else {
            return false;
        };
        // Same origin as this request, whatever the path: an in-frame link is cross-path.
        url.scheme() == *scheme
            && url.host_str() == Some(host.split(':').next().unwrap_or(host))
            && url
                .query_pairs()
                .any(|(key, value)| key == FRAME_PARAM && value == "1")
    })
}

/// `hx-boost` requests get the inner component only; first loads get the whole document.
pub fn is_htmx(headers: &header::HeaderMap) -> bool {
    headers.contains_key("hx-request")
}

pub fn render(
    req: &Request,
    page: impl FnOnce() -> maud::Markup,
    fragment: impl FnOnce() -> maud::Markup,
) -> impl IntoResponse {
    let fragment_only = is_htmx(req.headers());
    let body = if fragment_only {
        fragment().into_string()
    } else {
        page().into_string()
    };
    Html(body)
}

#[cfg(test)]
pub mod tests {
    // A fresh project writes SPEC/html; the demo home is only ever opted into (SPEC_HTML_DIR).
    #[cfg(feature = "preview")]
    #[test]
    fn prototypes_default_to_the_projects_own_home_not_the_demo() {
        assert_eq!(super::DEFAULT_SPEC_HTML_DIR, "SPEC/html");
    }

    use axum::body::Body;
    use axum::http::{Request, StatusCode};

    #[cfg(feature = "preview")]
    #[tokio::test]
    async fn the_shell_shows_the_bar_once_and_the_frame_none() {
        let (status, body) = get("/").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.matches("id=\"preview-bar\"").count(), 1);
        assert_eq!(body.matches("id=\"preview-frame\"").count(), 1);

        let (status, frame) = get("/?__preview_frame=1").await;
        assert_eq!(status, StatusCode::OK);
        assert!(!frame.contains("id=\"preview-bar\""));
    }

    /// The Home link inside the frame drops the query; its referer is the frame document.
    #[cfg(feature = "preview")]
    #[tokio::test]
    async fn following_a_link_inside_the_frame_stays_inside_the_frame() {
        let request = Request::builder()
            .uri("/")
            .header("host", "127.0.0.1:3001")
            .header("referer", "http://127.0.0.1:3001/?__preview_frame=1")
            .body(Body::empty())
            .unwrap();
        let (status, body) = get_request(crate::routes::create_router(), request).await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            !body.contains("id=\"preview-bar\""),
            "a link click inside the frame must not answer with a second shell"
        );
        assert!(body.contains("id=\"main-content\""));
    }

    /// An in-frame link is cross-path: `/about` linking to `/` refers from `/about?__preview_frame=1`,
    /// and the frame must still get the clean document (the "click Home several times" report).
    #[cfg(feature = "preview")]
    #[tokio::test]
    async fn a_cross_path_frame_referer_stays_inside_the_frame() {
        let request = Request::builder()
            .uri("/")
            .header("host", "127.0.0.1:3001")
            .header("referer", "http://127.0.0.1:3001/about?__preview_frame=1")
            .body(Body::empty())
            .unwrap();
        let (status, body) = get_request(crate::routes::create_router(), request).await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            !body.contains("id=\"preview-bar\""),
            "a cross-path frame referer must not answer with a second shell"
        );
        assert!(body.contains("id=\"main-content\""));
    }

    /// A page elsewhere cannot make this server answer with the embedded version.
    #[cfg(feature = "preview")]
    #[tokio::test]
    async fn a_foreign_referer_does_not_count_as_the_frame() {
        let request = Request::builder()
            .uri("/")
            .header("host", "127.0.0.1:3001")
            .header("referer", "https://evil.example/?__preview_frame=1")
            .body(Body::empty())
            .unwrap();
        let (status, body) = get_request(crate::routes::create_router(), request).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.matches("id=\"preview-bar\"").count(), 1);
    }
    use axum::Router;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    pub async fn get_with(app: Router, path: &str) -> (StatusCode, String) {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        get_request(app, request).await
    }

    /// A prepared request, so headers (Host, Referer) can be part of the test.
    pub async fn get_request(app: Router, request: Request<Body>) -> (StatusCode, String) {
        let response = app.oneshot(request).await.unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    pub async fn get(path: &str) -> (StatusCode, String) {
        get_with(crate::routes::create_router(), path).await
    }
}
