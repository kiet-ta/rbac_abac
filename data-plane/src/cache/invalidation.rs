use futures_util::StreamExt;
use serde::Deserialize;
use tracing::{error, info};
use redis::Client;

use crate::cache::l1_moka::MokaCache;
use crate::cache::l2_redis::RedisWrapper;
use crate::metrics;

#[derive(Deserialize)]
struct InvalidationEvent {
    policy_id: String,
}

pub async fn listen_for_invalidations(client: Client, l1: MokaCache, l2: RedisWrapper) {
    let async_conn = match client.get_async_connection().await {
        Ok(c) => c,
        Err(e) => {
            error!("Failed to open Redis PubSub connection: {}", e);
            return;
        }
    };

    let mut pubsub_conn = async_conn.into_pubsub();

    if let Err(e) = pubsub_conn.subscribe("authz:cache_invalidation").await {
        error!("Failed to subscribe to invalidation channel: {}", e);
        return;
    }

    info!("Subscribed to authz:cache_invalidation Redis channel");

    let mut stream = pubsub_conn.on_message();

    while let Some(msg) = stream.next().await {
        let payload_bytes = msg.get_payload_bytes();

        let event = match serde_json::from_slice::<InvalidationEvent>(payload_bytes) {
            Ok(v) => v,
            Err(e) => {
                error!("Invalid invalidation JSON payload: {}", e);
                continue;
            }
        };

        info!("Received invalidation event for policy: {}", event.policy_id);
        metrics::inc_invalidation_event();

        // Evict from local L1
        l1.remove(&event.policy_id).await;

        // Evict from remote L2
        l2.remove(&event.policy_id).await;
        }
}
