use proxy_server::balancer::RoundRobinBalancer;
use proxy_server::config::ServerConfig;
use proxy_server::server::AsyncProxyServer;
use tokio::sync::watch;

#[test]
#[ignore = "unignore after implementing RoundRobinBalancer"]
fn round_robin_skips_unhealthy_upstreams() {
    let lb = RoundRobinBalancer::new(vec!["127.0.0.1:9001".into(), "127.0.0.1:9002".into()]);
    lb.mark_healthy("127.0.0.1:9001", false);
    assert_eq!(lb.next().as_deref(), Some("127.0.0.1:9002"));
    assert_eq!(lb.next().as_deref(), Some("127.0.0.1:9002"));
}

#[tokio::test]
#[ignore = "unignore after implementing AsyncProxyServer"]
async fn server_starts_and_stops_on_shutdown_signal() {
    let config = ServerConfig {
        bind_addr: "127.0.0.1:0".to_string(),
        ..ServerConfig::default()
    };
    let server = AsyncProxyServer::new(config);
    let (tx, rx) = watch::channel(false);
    let handle = tokio::spawn(async move { server.serve(rx).await });
    let _ = tx.send(true);
    let res = handle.await.expect("join");
    assert!(res.is_ok());
}
