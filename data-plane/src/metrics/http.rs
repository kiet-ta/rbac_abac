use axum::{http::{header, StatusCode}, response::IntoResponse, routing::get, Router};
use std::net::SocketAddr;
use std::sync::OnceLock;
use std::time::Instant;
use tracing::{error, info};

use crate::metrics::render_prometheus;

static STARTED_AT: OnceLock<Instant> = OnceLock::new();

pub async fn run_metrics_server(port: u16) {
    STARTED_AT.get_or_init(Instant::now);

    let app = Router::new()
        .route("/", get(root_handler))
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
    let uptime_seconds = STARTED_AT
        .get()
        .map(|started| started.elapsed().as_secs())
        .unwrap_or(0);

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        format!(
            "{{\"service\":\"authz-data-plane\",\"status\":\"ok\",\"uptime_seconds\":{}}}",
            uptime_seconds
        ),
    )
}

async fn readiness_handler() -> impl IntoResponse {
    let uptime_seconds = STARTED_AT
        .get()
        .map(|started| started.elapsed().as_secs())
        .unwrap_or(0);

    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        format!(
            "{{\"service\":\"authz-data-plane\",\"status\":\"ready\",\"uptime_seconds\":{}}}",
            uptime_seconds
        ),
    )
}

async fn root_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        "{\"service\":\"authz-data-plane\",\"endpoints\":[\"/metrics\",\"/health\",\"/ready\"]}".to_string(),
    )
}
