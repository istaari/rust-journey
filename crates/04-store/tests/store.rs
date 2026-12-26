use std::time::{Duration, SystemTime, UNIX_EPOCH};

use proxy_proto::{Response, StatusCode};
use proxy_store::cache::ResponseCache;
use proxy_store::crc::crc32;
use proxy_store::wal::AccessLogWal;

fn temp_path(name: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::env::temp_dir().join(format!("proxy_store_{name}_{nanos}"))
}

#[test]
#[ignore = "unignore after implementing crc32"]
fn crc32_known_vector() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
}

#[test]
#[ignore = "unignore after implementing AccessLogWal"]
fn wal_append_and_replay() {
    let path = temp_path("wal.bin");
    {
        let mut wal = AccessLogWal::open(&path).expect("open wal");
        wal.append(b"GET / HTTP/1.1 200").expect("append");
        wal.sync().expect("sync");
    }
    let frames = AccessLogWal::replay(&path).expect("replay");
    assert_eq!(frames, vec![b"GET / HTTP/1.1 200".to_vec()]);
    let _ = std::fs::remove_file(path);
}

#[test]
#[ignore = "unignore after implementing ResponseCache"]
fn cache_put_get_and_expiry() {
    let dir = temp_path("cache_dir");
    let mut cache = ResponseCache::open(&dir, 1024 * 1024).expect("open cache");
    let resp = Response::new(StatusCode::OK, b"cached".to_vec());
    cache
        .put("GET:/", &resp, Duration::from_secs(60))
        .expect("put");
    assert_eq!(cache.get("GET:/").expect("get"), Some(resp));
    let _ = std::fs::remove_dir_all(dir);
}
