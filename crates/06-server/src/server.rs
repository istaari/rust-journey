use tokio::sync::watch;

use crate::config::ServerConfig;

pub struct AsyncProxyServer {
    _config: ServerConfig,
}

impl AsyncProxyServer {
    pub fn new(config: ServerConfig) -> Self {
        Self { _config: config }
    }

    pub async fn serve(&self, _shutdown: watch::Receiver<bool>) -> anyhow::Result<()> {
        // TODO: bind TcpListener, enforce semaphore backpressure, and handle connections until shutdown
        todo!("AsyncProxyServer::serve")
    }
}
