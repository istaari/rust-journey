use std::path::PathBuf;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub bind_addr: String,
    pub upstreams: Vec<String>,
    pub max_connections: usize,
    pub cache_dir: PathBuf,
    pub wal_path: PathBuf,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: "127.0.0.1:8080".to_string(),
            upstreams: vec!["127.0.0.1:9001".to_string()],
            max_connections: 256,
            cache_dir: PathBuf::from("data/cache"),
            wal_path: PathBuf::from("data/access.wal"),
        }
    }
}
