use std::marker::PhantomData;

pub struct RingBuffer<T> {
    _marker: PhantomData<T>,
}

impl<T> RingBuffer<T> {
    pub fn with_capacity(_capacity: usize) -> Self {
        // TODO: allocate Box<[MaybeUninit<T>]> buffer
        todo!("RingBuffer::with_capacity")
    }

    pub fn push(&mut self, _value: T) -> Result<(), T> {
        // TODO: write into tail slot if not full
        todo!("RingBuffer::push")
    }

    pub fn pop(&mut self) -> Option<T> {
        // TODO: read from head slot if non-empty
        todo!("RingBuffer::pop")
    }

    pub fn len(&self) -> usize {
        // TODO: return number of initialized elements
        todo!("RingBuffer::len")
    }

    pub fn is_empty(&self) -> bool {
        // TODO: return true when len == 0
        todo!("RingBuffer::is_empty")
    }

    pub fn capacity(&self) -> usize {
        // TODO: return fixed buffer capacity
        todo!("RingBuffer::capacity")
    }
}

impl<T> Drop for RingBuffer<T> {
    fn drop(&mut self) {
        // TODO: drop any remaining initialized elements in place
        todo!("RingBuffer::drop")
    }
}
