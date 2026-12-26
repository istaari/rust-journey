use std::sync::Arc;

use proxy_proto::{Response, StatusCode};
use proxy_sync::server::SyncServer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server = SyncServer::new("127.0.0.1:8080", 4)?;
    let handler = Arc::new(|_req: &proxy_proto::Request<'_>| {
        Response::new(StatusCode::OK, b"hello from sync server\n".to_vec())
    });
    server.serve(handler)?;
    Ok(())
}
