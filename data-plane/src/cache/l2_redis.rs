use redis::AsyncCommands;
use crate::authzpb::AstNode;

#[derive(Clone)]
pub struct RedisWrapper {
    client: redis::Client,
}

impl RedisWrapper {
    pub fn new(client: redis::Client) -> Self {
        Self { client }
    }

    pub async fn get(&self, key: &str) -> Option<AstNode> {
        let mut conn = match self.client.get_multiplexed_async_connection().await {
            Ok(c) => c,
            Err(_) => return None,
        };

        let result: redis::RedisResult<String> = conn.get(format!("authz:policy:{}", key)).await;
        
        match result {
            Ok(json_str) => {
                serde_json::from_str(&json_str).ok()
            }
            Err(_) => None,
        }
    }

    pub async fn set(&self, key: String, value: AstNode) {
        let mut conn = match self.client.get_multiplexed_async_connection().await {
            Ok(c) => c,
            Err(_) => return,
        };

        if let Ok(json_str) = serde_json::to_string(&value) {
            let _: redis::RedisResult<()> = conn.set_ex(
                format!("authz:policy:{}", key),
                json_str,
                3600 // 1 hour L2 TTL
            ).await;
        }
    }

    pub async fn remove(&self, key: &str) {
        if let Ok(mut conn) = self.client.get_multiplexed_async_connection().await {
            let _: redis::RedisResult<()> = conn.del(format!("authz:policy:{}", key)).await;
        }
    }
}
