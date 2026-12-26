#[derive(Debug, Clone)]
pub struct Upstream {
    pub addr: String,
    pub healthy: bool,
}

pub struct RoundRobinBalancer;

impl RoundRobinBalancer {
    pub fn new(_upstreams: Vec<String>) -> Self {
        // TODO: store upstreams and atomic round-robin cursor
        todo!("RoundRobinBalancer::new")
    }

    pub fn next(&self) -> Option<String> {
        // TODO: select next healthy upstream atomically
        todo!("RoundRobinBalancer::next")
    }

    pub fn mark_healthy(&self, _addr: &str, _healthy: bool) {
        // TODO: update upstream health status
        todo!("RoundRobinBalancer::mark_healthy")
    }
}
