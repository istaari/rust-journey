use std::borrow::Cow;

use crate::error::ProtoError;
use crate::types::{Header, StatusCode, Version};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub version: Version,
    pub status: StatusCode,
    pub headers: Vec<Header<'static>>,
    pub body: Vec<u8>,
}

impl Response {
    pub fn new(_status: StatusCode, _body: impl Into<Vec<u8>>) -> Self {
        // TODO: construct an HTTP/1.1 response with default headers
        todo!("new response")
    }

    pub fn with_header(
        self,
        _name: impl Into<Cow<'static, str>>,
        _value: impl Into<Cow<'static, str>>,
    ) -> Self {
        // TODO: append header to response
        todo!("with_header")
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        // TODO: serialize HTTP/1.1 response wire format
        todo!("serialize response")
    }

    pub fn parse(_input: &[u8]) -> Result<Self, ProtoError> {
        // TODO: parse HTTP/1.1 response from bytes
        todo!("parse response")
    }
}
