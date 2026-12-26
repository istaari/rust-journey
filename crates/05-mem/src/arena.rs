pub struct ByteArena;

impl ByteArena {
    pub fn with_capacity(_capacity: usize) -> Self {
        // TODO: allocate backing MaybeUninit<u8> buffer
        todo!("ByteArena::with_capacity")
    }

    pub fn alloc(&mut self, _len: usize, _align: usize) -> Option<&mut [u8]> {
        // TODO: bump-allocate aligned slice from arena
        todo!("ByteArena::alloc")
    }

    pub fn reset(&mut self) {
        // TODO: reset bump cursor to 0
        todo!("ByteArena::reset")
    }

    pub fn used(&self) -> usize {
        // TODO: return bytes currently allocated
        todo!("ByteArena::used")
    }
}
