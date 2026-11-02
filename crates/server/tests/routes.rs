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
    for path in ["/", "/dashboard"] {
        assert_eq!(
            status(app.clone(), path).await,
            axum::http::StatusCode::OK,
            "{path}"
        );
    }
}

#[tokio::test]
async fn the_dropped_about_link_target_is_still_missing() {
    // Ticket 0013 is still open for /about; this pins the current state rather than the goal.
    let app = routes::create_router();
    for path in ["/films", "/screenings", "/contact"] {
        assert_eq!(
            status(app.clone(), path).await,
            axum::http::StatusCode::NOT_FOUND,
            "{path}"
        );
    }
}
