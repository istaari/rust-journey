use proxy_mem::arena::ByteArena;
use proxy_mem::header::CacheHeader;
use proxy_mem::mmap::MmapFile;
use proxy_mem::ring::RingBuffer;

#[test]
#[ignore = "unignore after implementing RingBuffer"]
fn ring_buffer_wraparound() {
    let mut ring = RingBuffer::with_capacity(2);
    assert!(ring.push(10).is_ok());
    assert!(ring.push(20).is_ok());
    assert_eq!(ring.push(30), Err(30));
    assert_eq!(ring.pop(), Some(10));
    assert!(ring.push(30).is_ok());
    assert_eq!(ring.pop(), Some(20));
    assert_eq!(ring.pop(), Some(30));
}

#[test]
#[ignore = "unignore after implementing ByteArena"]
fn byte_arena_alignment_and_reset() {
    let mut arena = ByteArena::with_capacity(64);
    let buf = arena.alloc(12, 8).expect("alloc");
    assert_eq!(buf.len(), 12);
    assert_eq!((buf.as_ptr() as usize) % 8, 0);
    arena.reset();
    assert_eq!(arena.used(), 0);
}

#[test]
#[ignore = "unignore after implementing CacheHeader"]
fn cache_header_layout_and_round_trip() {
    assert_eq!(CacheHeader::SIZE, 16);
    let hdr = CacheHeader {
        magic: *b"PCAC",
        version: 1,
        flags: 0,
        body_len: 128,
        crc32: 0xDEAD_BEEF,
    };
    assert_eq!(CacheHeader::from_bytes(&hdr.to_bytes()), hdr);
}

#[test]
#[ignore = "unignore after implementing MmapFile"]
fn mmap_file_reads_contents() {
    let path = std::env::temp_dir().join("proxy_mem_mmap_smoke.txt");
    std::fs::write(&path, b"hello mmap").expect("write");
    let mapped = MmapFile::open(&path).expect("mmap");
    assert_eq!(mapped.as_bytes(), b"hello mmap");
    let _ = std::fs::remove_file(path);
}
