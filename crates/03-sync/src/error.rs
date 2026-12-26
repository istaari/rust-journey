use thiserror::Error;

#[derive(Debug, Error)]
pub enum SyncError {
    #[error("thread pool has shut down")]
    PoolShutdown,
    #[error("worker count must be greater than zero")]
    ZeroWorkers,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("protocol error: {0}")]
    Proto(#[from] proxy_proto::ProtoError),
}
