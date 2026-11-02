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

/// Prototypes are read from the project's own `SPEC/html`; `SPEC_HTML_DIR` overrides it and the
/// demo stack points that at `SPEC/demo/html` explicitly (compose, `dev-stack.sh`, `e2e`).
#[cfg(feature = "preview")]
pub const DEFAULT_SPEC_HTML_DIR: &str = "SPEC/html";

/// Router as `main` builds it: prototype directory from `SPEC_HTML_DIR`.
#[cfg(feature = "preview")]
pub fn create_router() -> Router {
    build(
        &preview::PreviewConfig::from_env()
            .html_dir
            .to_string_lossy(),
    )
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
        html_dir: spec_html_dir.into(),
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
        .nest_service("/assets", ServeDir::new("SPEC/demo/assets"))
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
