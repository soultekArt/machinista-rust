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
    for path in ["/", "/about", "/dashboard", "/__health"] {
        assert_eq!(
            status(app.clone(), path).await,
            axum::http::StatusCode::OK,
            "{path}"
        );
    }
}

/// `/about` was the only route demo-0013 kept; these three were dropped (demo-0013/0015) and stay
/// gone, so a link to them is a bug the home link test forbids.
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
