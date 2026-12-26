use crate::error::SyncError;

pub struct ThreadPool;

impl ThreadPool {
    pub fn new(_num_workers: usize) -> Result<Self, SyncError> {
        // TODO: spawn worker threads reading jobs from an mpsc channel
        todo!("ThreadPool::new")
    }

    pub fn execute<F>(&self, _job: F) -> Result<(), SyncError>
    where
        F: FnOnce() + Send + 'static,
    {
        // TODO: send job to worker channel
        todo!("ThreadPool::execute")
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        // TODO: close channel and join worker threads gracefully
        todo!("ThreadPool::drop")
    }
}
