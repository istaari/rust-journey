use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use proxy_sync::map::ShardedMap;
use proxy_sync::metrics::AtomicMetrics;
use proxy_sync::pool::ThreadPool;
use proxy_sync::rate_limit::TokenBucket;

#[test]
#[ignore = "unignore after implementing ThreadPool"]
fn thread_pool_runs_jobs() {
    let pool = ThreadPool::new(2).expect("pool");
    let count = Arc::new(AtomicUsize::new(0));
    for _ in 0..8 {
        let count = Arc::clone(&count);
        pool.execute(move || {
            count.fetch_add(1, Ordering::Relaxed);
        })
        .expect("execute");
    }
    drop(pool);
    assert_eq!(count.load(Ordering::SeqCst), 8);
}

#[test]
#[ignore = "unignore after implementing AtomicMetrics"]
fn atomic_metrics_counts() {
    let metrics = AtomicMetrics::new();
    metrics.inc_requests();
    metrics.inc_errors();
    assert_eq!(metrics.requests(), 1);
    assert_eq!(metrics.errors(), 1);
}

#[test]
#[ignore = "unignore after implementing ShardedMap"]
fn sharded_map_crud() {
    let map = ShardedMap::new(4);
    assert_eq!(map.insert("a".to_string(), 1), None);
    assert_eq!(map.get_cloned(&"a".to_string()), Some(1));
    assert_eq!(map.remove(&"a".to_string()), Some(1));
}

#[test]
#[ignore = "unignore after implementing TokenBucket"]
fn token_bucket_limits_burst() {
    let bucket = TokenBucket::new(2, 1);
    assert!(bucket.try_acquire(2));
    assert!(!bucket.try_acquire(1));
}
