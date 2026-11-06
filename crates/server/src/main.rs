use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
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

    let app = server::routes::create_router();

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("PORT must be a number");

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|err| {
            tracing::error!("Cannot bind {addr}: {err}");
            std::process::exit(1);
        });
    if let Err(err) = axum::serve(listener, app).await {
        tracing::error!("Server stopped: {err}");
        std::process::exit(1);
    }
}
