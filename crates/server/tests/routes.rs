//! Routes that must not 404 for a visitor, and paths that no longer exist.

use axum::Router;
use server::routes;

async fn status(app: Router, path: &str) -> axum::http::StatusCode {
    use tower::ServiceExt;
    app.oneshot(
        axum::http::Request::builder()
            .uri(path)
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await
    .unwrap()
    .status()
}

#[tokio::test]
async fn existing_pages_answer() {
    let app = routes::create_router();
    for path in ["/", "/about", "/__health"] {
        assert_eq!(
            status(app.clone(), path).await,
            axum::http::StatusCode::OK,
            "{path}"
        );
    }
}

/// `/about` was the only route demo-0013 kept; these three were dropped (demo-0013/0015) and stay
/// gone, so a link to them is a bug the home link test forbids.
/// 0025: the stub dashboard is deleted, not emptied - a new project writes its own pages.
#[tokio::test]
async fn the_stub_dashboard_is_gone() {
    let app = routes::create_router();
    assert_eq!(
        status(app, "/dashboard").await,
        axum::http::StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn the_dropped_nav_targets_are_still_missing() {
    let app = routes::create_router();
    for path in ["/films", "/screenings", "/contact"] {
        assert_eq!(
            status(app.clone(), path).await,
            axum::http::StatusCode::NOT_FOUND,
            "{path}"
        );
    }
}

/// 0021: the service worker answers in both builds; only the page decides whether it registers.
#[tokio::test]
async fn the_service_worker_is_served_and_never_cached() {
    use tower::ServiceExt;
    let response = routes::create_router()
        .oneshot(
            axum::http::Request::builder()
                .uri("/sw.js")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let headers = response.headers();
    assert_eq!(
        headers["content-type"], "text/javascript; charset=utf-8",
        "a worker must be served as JavaScript"
    );
    assert_eq!(headers["cache-control"], "no-cache");
    let body = http_body_util::BodyExt::collect(response.into_body())
        .await
        .unwrap()
        .to_bytes();
    let body = String::from_utf8(body.to_vec()).unwrap();
    assert!(body.contains("addEventListener(\"fetch\""));
    // Review routes are never cached: only `/assets/` and the CDN origins are intercepted.
    assert!(!body.contains("/__preview/"));
}
