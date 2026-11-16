//! The prod/preview split, asserted from outside the crate so it runs in the integration
//! test binary for whichever feature set is built:
//!   cargo test -p server                   -> review tooling absent
//!   cargo test -p server --features preview -> review tooling present
//!
//! Route presence is asserted through the inspect script (always 200 with the feature). The
//! prototype file is looked up relative to the process cwd, which cargo sets elsewhere, so
//! `/__preview/prototype/index` legitimately answers 404 here; `e2e/compare.mjs` covers it
//! against the running app.

use axum::http::StatusCode;
use axum::{body::Body, http::Request, Router};
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn get(app: Router, path: &str) -> (StatusCode, String) {
    let response = app
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[test]
fn compiled_flag_matches_the_route_expectation() {
    assert_eq!(server::PREVIEW_COMPILED, cfg!(feature = "preview"));
}

#[tokio::test]
async fn review_routes_follow_the_feature_set() {
    let app = server::routes::create_router();
    for path in [
        "/__preview/inspect.js",
        "/__preview/prototype/index",
        "/__preview/comments?view=index",
    ] {
        let (status, _body) = get(app.clone(), path).await;
        if cfg!(feature = "preview") {
            // Present: the inspect script always answers 200; the other two depend on files
            // (prototype dir, PocketBase token) that the test process may not have.
            if path == "/__preview/inspect.js" {
                assert_eq!(
                    status,
                    StatusCode::OK,
                    "{path} must be served in a preview build"
                );
            }
        } else {
            assert_eq!(
                status,
                StatusCode::NOT_FOUND,
                "{path} must not exist in a prod build"
            );
        }
    }
}

#[tokio::test]
async fn home_page_shows_the_review_bar_only_with_the_feature() {
    let (status, body) = get(server::routes::create_router(), "/").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body.contains("id=\"preview-bar\""),
        cfg!(feature = "preview")
    );
}

/// The subscribe write is app behaviour, not review tooling: it exists in both builds, and a GET
/// on it is a 405 rather than a 404, which is what "the route is mounted" looks like.
#[tokio::test]
async fn the_subscribe_route_exists_in_both_builds() {
    let app = server::routes::create_router();
    let (status, _) = get(app, "/subscribe").await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
}
