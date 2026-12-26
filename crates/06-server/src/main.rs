use proxy_server::config::ServerConfig;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let health_route = proxy_macros::path_pattern!("/health");
    tracing::info!(route = health_route, "starting proxy-server");

    proxy_server::run(ServerConfig::default()).await
}
