//! Zero-copy HTTP/1.1 protocol types, parser, encoder, and declarative macros.

pub mod error;
pub mod macros;
pub mod request;
pub mod response;
pub mod types;

pub use error::ProtoError;
pub use request::Request;
pub use response::Response;
pub use types::{Header, Method, StatusCode, Version};
