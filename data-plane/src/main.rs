mod cache;
mod config;
mod engine;
mod metrics;
mod observability;
mod server;
mod translator;

use std::net::SocketAddr;
use tokio::signal;
use tokio::time::{interval, Duration};
use tonic::transport::Server;
use tracing::info;

// Import generated types from tonic
pub mod authzpb {
    tonic::include_proto!("authz");
}

use crate::cache::l1_moka::MokaCache;
use crate::cache::l2_redis::RedisWrapper;
use crate::cache::invalidation;
use crate::config::AppConfig;
use crate::metrics::http::run_metrics_server;
use crate::metrics::snapshot as metrics_snapshot;
use crate::observability::{init_tracing, shutdown_tracing, TracingMode};
use crate::server::handlers::AuthzServiceHandler;
use authzpb::data_plane_service_server::DataPlaneServiceServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Load and validate startup config
    let cfg = AppConfig::from_env().map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("Invalid configuration: {}", e))
    })?;

    // 2. Initialize tracing (stdout by default, OTLP when configured)
    let tracing_mode = init_tracing(&cfg)?;
    info!(
        app_env = cfg.app_env,
        otel_enabled = matches!(tracing_mode, TracingMode::Otlp),
        "Starting AuthZ Rust Data Plane"
    );

    // 3. Build L1 Moka Cache (In-Memory)
    let l1_cache = MokaCache::new(10_000, 60 * 5); // 10k items, 5 mins TTL
    info!("L1 Moka Cache initialized");

    // 4. Connect to L2 Redis
    let redis_client = redis::Client::open(cfg.redis_url.clone())?;
    let mut redis_health_conn = redis_client.get_multiplexed_async_connection().await?;
    let _: String = redis::cmd("PING").query_async(&mut redis_health_conn).await?;
    let rdb = RedisWrapper::new(redis_client.clone());
    info!("L2 Redis connection established");

    // 5. Connect to Go Control Plane (for Cache Misses)
    let go_grpc_url = cfg.control_plane_grpc_url();
    let metrics_http_port = cfg.data_plane_metrics_port;
    let data_plane_grpc_port = cfg.data_plane_grpc_port;
    let fallback_timeout_ms = cfg.control_plane_fallback_timeout_ms;
    let fallback_retries = cfg.control_plane_fallback_retries;
    let fallback_backoff_ms = cfg.control_plane_fallback_backoff_ms;
    
    // 6. Spawn Tokio background task for Redis Pub/Sub Cache Invalidation
    let subscriber_client = redis_client.clone();
    let cache_ref = l1_cache.clone();
    let l2_ref = rdb.clone();
    
    tokio::spawn(async move {
        invalidation::listen_for_invalidations(subscriber_client, cache_ref, l2_ref).await;
    });

    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(60));

        loop {
            ticker.tick().await;
            let snapshot = metrics_snapshot();
            info!(
                check_permission_requests_total = snapshot.check_permission_requests_total,
                check_permission_allowed_total = snapshot.check_permission_allowed_total,
                check_permission_denied_total = snapshot.check_permission_denied_total,
                invalid_requests_total = snapshot.invalid_requests_total,
                translate_ast_requests_total = snapshot.translate_ast_requests_total,
                cache_l1_hits_total = snapshot.cache_l1_hits_total,
                cache_l2_hits_total = snapshot.cache_l2_hits_total,
                cache_fallback_total = snapshot.cache_fallback_total,
                cache_fallback_retry_total = snapshot.cache_fallback_retry_total,
                cache_fallback_success_total = snapshot.cache_fallback_success_total,
                cache_fallback_errors_total = snapshot.cache_fallback_errors_total,
                cache_fallback_latency_ms_total = snapshot.cache_fallback_latency_ms_total,
                cache_fallback_latency_samples_total = snapshot.cache_fallback_latency_samples_total,
                invalidation_events_total = snapshot.invalidation_events_total,
                "Data plane metrics snapshot"
            );
        }
    });

    tokio::spawn(async move {
        run_metrics_server(metrics_http_port).await;
    });

    // 7. Build and Start Tonic gRPC Server
    let addr: SocketAddr = format!("0.0.0.0:{}", data_plane_grpc_port).parse()?;
    let addr_str = format!("0.0.0.0:{}", addr.port());

    let authz_handler = AuthzServiceHandler::new(
        l1_cache,
        rdb,
        go_grpc_url,
        Duration::from_millis(fallback_timeout_ms),
        fallback_retries,
        fallback_backoff_ms,
    )
    .await?;
    let svc = DataPlaneServiceServer::new(authz_handler);

    info!("DataPlane gRPC Server listening on {}", addr_str);

    Server::builder()
        .add_service(svc)
        .serve_with_shutdown(addr_str.parse()?, shutdown_signal())
        .await?;

    info!("Server shutdown cleanly");
    shutdown_tracing();

    Ok(())
}

// Graceful Shutdown handler
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            info!("Received Ctrl+C, shutting down gracefully");
        },
        _ = terminate => {
            info!("Received SIGTERM, shutting down gracefully");
        },
    }
}
