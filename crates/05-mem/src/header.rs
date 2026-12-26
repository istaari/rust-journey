#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheHeader {
    pub magic: [u8; 4],
    pub version: u16,
    pub flags: u16,
    pub body_len: u32,
    pub crc32: u32,
}

impl CacheHeader {
    pub const SIZE: usize = core::mem::size_of::<Self>();

    pub fn to_bytes(&self) -> [u8; Self::SIZE] {
        // TODO: encode fixed-size C-layout header bytes
        todo!("CacheHeader::to_bytes")
    }

    pub fn from_bytes(_bytes: &[u8; Self::SIZE]) -> Self {
        // TODO: decode fixed-size C-layout header bytes
        todo!("CacheHeader::from_bytes")
    }
}
