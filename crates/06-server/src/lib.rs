//! Async Tokio HTTP/1.1 reverse proxy server integrating all workspace crates.

pub mod balancer;
pub mod config;
pub mod middleware;
pub mod proxy;
pub mod server;

use config::ServerConfig;

pub async fn run(_config: ServerConfig) -> anyhow::Result<()> {
    // TODO: wire AsyncProxyServer, signal handling, and graceful shutdown
    todo!("proxy_server::run")
}
