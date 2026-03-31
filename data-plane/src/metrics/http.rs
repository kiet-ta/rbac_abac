use axum::{http::header, response::IntoResponse, routing::get, Router};
use std::net::SocketAddr;
use tracing::{error, info};

use crate::metrics::render_prometheus;

pub async fn run_metrics_server(port: u16) {
    let app = Router::new()
        .route("/metrics", get(metrics_handler))
        .route("/health", get(health_handler))
        .route("/ready", get(readiness_handler));
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    info!("DataPlane metrics HTTP server listening on {}", addr);

    if let Err(err) = axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
    {
        error!("DataPlane metrics HTTP server failed: {}", err);
    }
}

async fn metrics_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/plain; version=0.0.4")],
        render_prometheus(),
    )
}

async fn health_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/json")],
        "{\"status\":\"ok\"}",
    )
}

async fn readiness_handler() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/json")],
        "{\"status\":\"ready\"}",
    )
}
