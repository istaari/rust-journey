use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProtoError {
    #[error("invalid request line")]
    InvalidRequestLine,
    #[error("invalid HTTP method")]
    InvalidMethod,
    #[error("invalid HTTP version")]
    InvalidVersion,
    #[error("invalid header")]
    InvalidHeader,
    #[error("incomplete HTTP message")]
    Incomplete,
    #[error("invalid UTF-8")]
    InvalidUtf8,
}
