mod cache;
mod engine;
mod metrics;
mod server;
mod translator;

use std::env;
use std::net::SocketAddr;
use tokio::signal;
use tokio::time::{interval, Duration};
use tonic::transport::Server;
use tracing::{info, Level};

// Import generated types from tonic
pub mod authzpb {
    tonic::include_proto!("authz");
}

use crate::cache::l1_moka::MokaCache;
use crate::cache::l2_redis::RedisWrapper;
use crate::cache::invalidation;
use crate::metrics::http::run_metrics_server;
use crate::metrics::snapshot as metrics_snapshot;
use crate::server::handlers::AuthzServiceHandler;
use authzpb::data_plane_service_server::DataPlaneServiceServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("Starting AuthZ Rust Data Plane...");

    // 2. Build L1 Moka Cache (In-Memory)
    let l1_cache = MokaCache::new(10_000, 60 * 5); // 10k items, 5 mins TTL
    info!("L1 Moka Cache initialized");

    // 3. Connect to L2 Redis
    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string());
    let redis_client = redis::Client::open(redis_url.clone())?;
    let rdb = RedisWrapper::new(redis_client.clone());
    info!("L2 Redis connection established");

    // 4. Connect to Go Control Plane (for Cache Misses)
    let go_grpc_port = env::var("CONTROL_PLANE_GRPC_PORT").unwrap_or_else(|_| "50051".to_string());
    let go_grpc_url = format!("http://localhost:{}", go_grpc_port);
    let fallback_timeout_ms = env::var("CONTROL_PLANE_FALLBACK_TIMEOUT_MS")
        .unwrap_or_else(|_| "2000".to_string())
        .parse::<u64>()
        .unwrap_or(2000);
    
    // 5. Spawn Tokio background task for Redis Pub/Sub Cache Invalidation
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
                cache_fallback_success_total = snapshot.cache_fallback_success_total,
                cache_fallback_errors_total = snapshot.cache_fallback_errors_total,
                cache_fallback_latency_ms_total = snapshot.cache_fallback_latency_ms_total,
                cache_fallback_latency_samples_total = snapshot.cache_fallback_latency_samples_total,
                invalidation_events_total = snapshot.invalidation_events_total,
                "Data plane metrics snapshot"
            );
        }
    });

    let metrics_http_port = env::var("DATA_PLANE_METRICS_PORT")
        .unwrap_or_else(|_| "9090".to_string())
        .parse::<u16>()
        .unwrap_or(9090);

    tokio::spawn(async move {
        run_metrics_server(metrics_http_port).await;
    });

    // 6. Build and Start Tonic gRPC Server
    let addr: SocketAddr = env::var("DATA_PLANE_GRPC_PORT")
        .unwrap_or_else(|_| "50052".to_string())
        .parse()
        .unwrap();
    let addr_str = format!("0.0.0.0:{}", addr.port());

    let authz_handler = AuthzServiceHandler::new(
        l1_cache,
        rdb,
        go_grpc_url,
        Duration::from_millis(fallback_timeout_ms),
    )
    .await?;
    let svc = DataPlaneServiceServer::new(authz_handler);

    info!("DataPlane gRPC Server listening on {}", addr_str);

    Server::builder()
        .add_service(svc)
        .serve_with_shutdown(addr_str.parse()?, shutdown_signal())
        .await?;

    info!("Server shutdown cleanly");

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
