use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use proxy_mem::mmap::MmapFile;
use proxy_proto::{Request, Response};
use proxy_store::cache::ResponseCache;
use proxy_sync::rate_limit::TokenBucket;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait Service: Send + Sync {
    fn call<'a>(&'a self, req: Request<'a>) -> BoxFuture<'a, anyhow::Result<Response>>;
}

pub trait Layer<S> {
    type Service: Service;

    fn layer(&self, inner: S) -> Self::Service;
}

pub struct RateLimitLayer {
    pub bucket: Arc<TokenBucket>,
}

pub struct CacheLayer {
    pub cache: Arc<Mutex<ResponseCache>>,
}

pub struct StaticFileLayer {
    pub mapped: Option<Arc<MmapFile>>,
}
