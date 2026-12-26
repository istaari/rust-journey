use std::io;
use std::path::Path;

// TODO: implement `unsafe impl Send + Sync for MmapFile` once read-only mapping invariants hold.
pub struct MmapFile;

impl MmapFile {
    pub fn open(_path: impl AsRef<Path>) -> io::Result<Self> {
        // TODO: open file, query metadata len, and call libc::mmap(PROT_READ, MAP_PRIVATE)
        todo!("MmapFile::open")
    }

    pub fn as_bytes(&self) -> &[u8] {
        // TODO: create slice from mapped pointer and length
        todo!("MmapFile::as_bytes")
    }

    pub fn len(&self) -> usize {
        // TODO: return mapped byte length
        todo!("MmapFile::len")
    }

    pub fn is_empty(&self) -> bool {
        // TODO: return true when len == 0
        todo!("MmapFile::is_empty")
    }
}

impl Drop for MmapFile {
    fn drop(&mut self) {
        // TODO: call libc::munmap when len > 0
        todo!("MmapFile::drop")
    }
}
