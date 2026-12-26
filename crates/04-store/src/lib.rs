//! Binary-framed write-ahead access log (WAL), CRC32 checksums, and disk response cache.

pub mod cache;
pub mod crc;
pub mod error;
pub mod wal;
