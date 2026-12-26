use std::sync::Arc;

use proxy_proto::{Request, Response};

use crate::error::SyncError;

pub type SyncHandler = Arc<dyn Fn(&Request<'_>) -> Response + Send + Sync>;

pub struct SyncServer;

impl SyncServer {
    pub fn new(_addr: impl Into<String>, _workers: usize) -> Result<Self, SyncError> {
        // TODO: store bind address and initialize ThreadPool
        todo!("SyncServer::new")
    }

    pub fn serve(&self, _handler: SyncHandler) -> Result<(), SyncError> {
        // TODO: accept TcpListener connections and dispatch to ThreadPool
        todo!("SyncServer::serve")
    }
}
