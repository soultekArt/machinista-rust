pub mod routes;
pub mod views;

/// Whether review tooling was compiled in. Read by tests and served at `/__health`.
pub const PREVIEW_COMPILED: bool = cfg!(feature = "preview");

/// The server is up, and whether this binary carries the review tooling.
pub async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({ "status": "ok", "preview": PREVIEW_COMPILED }))
}
