use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::StoreError;

pub const WAL_MAGIC: [u8; 4] = *b"PWAL";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessLogEntry {
    pub timestamp_ms: u64,
    pub method: String,
    pub target: String,
    pub status: u16,
}

pub struct AccessLogWal;

impl AccessLogWal {
    pub fn open(_path: impl AsRef<Path>) -> Result<Self, StoreError> {
        // TODO: open or create WAL file with BufWriter and validate/write header
        todo!("AccessLogWal::open")
    }

    pub fn append(&mut self, _payload: &[u8]) -> Result<(), StoreError> {
        // TODO: write binary frame (magic/version/len/crc32/payload)
        todo!("AccessLogWal::append")
    }

    pub fn sync(&mut self) -> Result<(), StoreError> {
        // TODO: flush BufWriter and fsync file
        todo!("AccessLogWal::sync")
    }

    pub fn replay(_path: impl AsRef<Path>) -> Result<Vec<Vec<u8>>, StoreError> {
        // TODO: read frames with BufReader, verify CRC32, and handle truncated tail
        todo!("AccessLogWal::replay")
    }
}
