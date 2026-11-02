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

fn base() -> Router {
    Router::new()
        .route("/", get(home::home_handler))
        .route("/dashboard", get(dashboard::dashboard_handler))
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

/// The Compare panel loads the implemented page in a frame: no review bar inside it.
pub const FRAME_PARAM: &str = "__preview_frame";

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

/// True when the request is the Compare panel's implemented side (no layout/bar expected).
pub fn is_frame(req: &Request) -> bool {
    req.uri().query().is_some_and(|query| {
        query
            .split('&')
            .any(|pair| pair == format!("{FRAME_PARAM}=1"))
    })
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

    #[tokio::test]
    async fn the_frame_flag_serves_the_view_without_the_review_bar() {
        let (status, body) = get("/?__preview_frame=1").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("id=\"main-content\""));
        assert!(!body.contains("preview-bar"));
    }
    use axum::Router;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    pub async fn get_with(app: Router, path: &str) -> (StatusCode, String) {
        let response = app
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    pub async fn get(path: &str) -> (StatusCode, String) {
        get_with(crate::routes::create_router(), path).await
    }
}
