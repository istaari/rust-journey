pub struct TokenBucket;

impl TokenBucket {
    pub fn new(_capacity: u64, _refill_per_sec: u64) -> Self {
        // TODO: initialize token bucket state
        todo!("TokenBucket::new")
    }

    pub fn try_acquire(&self, _tokens: u64) -> bool {
        // TODO: refill based on elapsed time and consume tokens if available
        todo!("TokenBucket::try_acquire")
    }
}
