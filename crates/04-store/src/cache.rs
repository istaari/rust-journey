use std::path::Path;
use std::time::Duration;

use proxy_proto::Response;
use serde::{Deserialize, Serialize};

use crate::error::StoreError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheMetadata {
    pub key: String,
    pub expires_at_ms: u64,
    pub size_bytes: usize,
}

pub struct ResponseCache;

impl ResponseCache {
    pub fn open(_dir: impl AsRef<Path>, _max_bytes: usize) -> Result<Self, StoreError> {
        // TODO: initialize cache directory and load existing metadata index
        todo!("ResponseCache::open")
    }

    pub fn get(&self, _key: &str) -> Result<Option<Response>, StoreError> {
        // TODO: check TTL, read cached entry from disk, and decode Response
        todo!("ResponseCache::get")
    }

    pub fn put(
        &mut self,
        _key: &str,
        _response: &Response,
        _ttl: Duration,
    ) -> Result<(), StoreError> {
        // TODO: evict if over max_bytes, persist entry, and update metadata
        todo!("ResponseCache::put")
    }

    pub fn compact(&mut self) -> Result<(), StoreError> {
        // TODO: remove expired entries from disk and index
        todo!("ResponseCache::compact")
    }
}
