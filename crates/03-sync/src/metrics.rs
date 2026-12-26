#[derive(Debug, Default)]
pub struct AtomicMetrics;

impl AtomicMetrics {
    pub fn new() -> Self {
        // TODO: initialize atomic counters
        todo!("AtomicMetrics::new")
    }

    pub fn inc_requests(&self) {
        // TODO: increment request counter
        todo!("AtomicMetrics::inc_requests")
    }

    pub fn inc_errors(&self) {
        // TODO: increment error counter
        todo!("AtomicMetrics::inc_errors")
    }

    pub fn requests(&self) -> u64 {
        // TODO: load request counter
        todo!("AtomicMetrics::requests")
    }

    pub fn errors(&self) -> u64 {
        // TODO: load error counter
        todo!("AtomicMetrics::errors")
    }
}
