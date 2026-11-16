//! The server: Dioxus fullstack plus the plain Axum routes Dioxus does not serve. `/assets` is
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

pub fn main() {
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
    // `/assets` belongs to SPEC/assets (ADR 0003). Dioxus registers `/assets` itself for a bundle
    // `assets/` folder, and Axum panics on the duplicate. `dx` always creates it, empty, because
    // this app uses no `asset!`; drop it when empty, and refuse when something really is in it.
    let public = dioxus_public_path();
    let bundled = public.join("assets");
    if bundled.is_dir() {
        let empty = std::fs::read_dir(&bundled).is_ok_and(|mut dir| dir.next().is_none());
        if empty {
            let _ = std::fs::remove_dir(&bundled);
        } else {
            tracing::error!(
                "{} holds bundle assets; /assets is SPEC/assets. Copy them elsewhere or serve a different path.",
                bundled.display()
            );
            std::process::exit(2);
        }
    }

    let app = dioxus::server::router(App)
        .route("/__health", get(health))
        .route("/sw.js", get(service_worker))
        .nest_service("/assets", ServeDir::new("SPEC/assets"))
        .layer(TraceLayer::new_for_http());

    #[cfg(feature = "preview")]
    let app = app.merge(crate::preview::router());

    app
}

/// The server is up, and whether this binary carries the review tooling.
async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({ "status": "ok", "preview": PREVIEW_COMPILED }))
}

/// Where Dioxus finds its client bundle: the same rule dioxus-server uses (`DIOXUS_PUBLIC_PATH`,
/// else `public` beside the executable).
fn dioxus_public_path() -> std::path::PathBuf {
    if let Ok(path) = std::env::var("DIOXUS_PUBLIC_PATH") {
        return std::path::PathBuf::from(path);
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("public")))
        .unwrap_or_else(|| std::path::PathBuf::from("public"))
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
