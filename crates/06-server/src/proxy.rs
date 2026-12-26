use proxy_proto::{Request, Response};

pub async fn forward(_upstream: &str, _req: &Request<'_>) -> anyhow::Result<Response> {
    // TODO: connect via TcpStream, forward serialized request, and parse upstream Response
    todo!("proxy::forward")
}
