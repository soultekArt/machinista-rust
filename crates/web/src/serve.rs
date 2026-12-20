//! The server: Dioxus fullstack plus the plain Axum routes Dioxus does not serve. `/static` is
//! `SPEC/assets` here, in prod and preview alike, so the prototype and the app load the same files
//! (ADR 0003). Dioxus's own bundle lives under `/wasm`, because no `asset!` is used.

use axum::{
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use dioxus::server::axum;
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::app::App;

/// Whether review tooling was compiled in. Read by tests and served at `/__health`.
pub const PREVIEW_COMPILED: bool = cfg!(feature = "preview");

/// Fingerprint of the sources compiled into this binary (see `build.rs`). The browser checks compare
/// `/__health`'s build id with the one `scripts/build-preview.sh` just produced, so a stale process
/// on the port cannot silently pass a check run.
pub const BUILD_ID: &str = env!("WEB_BUILD_ID");

pub fn main() {
    if std::env::args().any(|arg| arg == "--build-id") {
        println!("{BUILD_ID}");
        return;
    }

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                // TraceLayer logs requests at DEBUG, so `info` alone would hide every one of them.
                "info,tower_http=debug".into()
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let mode = shared::AppMode::from_env(cfg!(feature = "preview")).unwrap_or_else(|why| {
        tracing::error!("{why}");
        std::process::exit(2);
    });
    tracing::info!("Mode {:?}", mode);

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("PORT must be a number");
    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Listening on {}", addr);

    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    runtime.block_on(async move {
        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .unwrap_or_else(|err| {
                tracing::error!("Cannot bind {addr}: {err}");
                std::process::exit(1);
            });
        if let Err(err) = axum::serve(listener, router()).await {
            tracing::error!("Server stopped: {err}");
            std::process::exit(1);
        }
    });
}

/// The Dioxus app router plus what it does not own: the health probe, the service worker and the
/// shared asset folder.
pub fn router() -> axum::Router {
    // SPEC/assets is served at `/static`, not `/assets`: Dioxus puts its own wasm bundle under
    // `/assets` in release builds, and Axum panics when two services claim one path.
    let app = dioxus::server::router(App)
        // The project is one page: the retired route answers 404 instead of the SPA fallback.
        .route("/about", get(|| async { StatusCode::NOT_FOUND }))
        .route("/__health", get(health))
        .route("/sw.js", get(service_worker))
        .nest_service("/static", ServeDir::new("SPEC/assets"))
        .layer(TraceLayer::new_for_http());

    #[cfg(feature = "preview")]
    let app = app.merge(crate::preview::router());

    app.merge(crate::manage::router())
}

/// The server is up, whether this binary carries the review tooling, and which build it is.
/// The browser checks use `build` and `pid` to reject or refresh a stale preview process.
async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "status": "ok",
        "preview": PREVIEW_COMPILED,
        "build": BUILD_ID,
        "pid": std::process::id(),
    }))
}

/// The service worker: served from either binary, but only a page without review tooling registers
/// it. `no-cache` so a new release's worker is fetched on the next visit, not a year later.
async fn service_worker() -> Response {
    let body = match std::fs::read("SPEC/assets/sw.js") {
        Ok(body) => body,
        Err(_) => return StatusCode::NOT_FOUND.into_response(),
    };
    (
        [
            (header::CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
            // Without it a worker at the site root could not claim scopes below `/` it was given.
            (
                header::HeaderName::from_static("service-worker-allowed"),
                "/",
            ),
        ],
        body,
    )
        .into_response()
}

#[cfg(all(test, not(feature = "preview")))]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    async fn status(uri: &str) -> StatusCode {
        // Dioxus' server router reads its public directory at construction; the unit test does not
        // need a built client, only an existing folder.
        let public = std::env::temp_dir().join(format!("web-prod-router-{}", std::process::id()));
        std::fs::create_dir_all(&public).unwrap();
        std::fs::write(
            public.join("index.html"),
            "<!doctype html><html><head><title>test</title></head><body><div id=\"main\"></div></body></html>",
        )
        .unwrap();
        std::env::set_var("DIOXUS_PUBLIC_PATH", &public);
        router()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap()
            .status()
    }

    /// The prod build has no review routes and the retired `/about` page is a 404; keep the split
    /// in the test set too, because `cargo clippy --all-features` cannot see this `cfg`.
    #[tokio::test]
    async fn the_prod_router_has_no_review_routes() {
        for path in [
            "/about",
            "/probe",
            "/library",
            "/api/list",
            "/__preview/prototype/index",
            "/__preview/inspect.js",
            "/__preview/comments",
            "/__preview/run",
        ] {
            assert_eq!(status(path).await, StatusCode::NOT_FOUND, "{path}");
        }
        assert_eq!(status("/__health").await, StatusCode::OK);
    }
}
