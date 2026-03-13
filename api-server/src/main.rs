//! Solana Transaction Parser API – thin REST layer over parser-core.
//! Run with: cargo run -p api-server
//! Default: http://localhost:3000

use axum::{routing::post, Router};
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;

mod handlers;
mod routes;

#[tokio::main]
async fn main() {
    use tracing_subscriber::EnvFilter;
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    let app = Router::new()
        .route("/parse-tx", post(handlers::parse_handler::parse_handler))
        .layer(TraceLayer::new_for_http());
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}
