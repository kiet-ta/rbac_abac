use moka::future::Cache;
use std::time::Duration;
use crate::authzpb::AstNode;

#[derive(Clone)]
pub struct MokaCache {
    inner: Cache<String, AstNode>,
}

impl MokaCache {
    pub fn new(max_capacity: u64, ttl_seconds: u64) -> Self {
        let cache = Cache::builder()
            .max_capacity(max_capacity)
            .time_to_live(Duration::from_secs(ttl_seconds))
            .build();
            
        Self { inner: cache }
    }

    pub async fn get(&self, key: &str) -> Option<AstNode> {
        self.inner.get(key).await
    }

    pub async fn set(&self, key: String, value: AstNode) {
        self.inner.insert(key, value).await;
    }

    pub async fn remove(&self, key: &str) {
        self.inner.invalidate(key).await;
    }
}
