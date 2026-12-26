use crate::error::ProtoError;
use crate::types::{Header, Method, Version};

#[derive(Debug, PartialEq, Eq)]
pub struct Request<'a> {
    pub method: Method,
    pub target: &'a str,
    pub version: Version,
    pub headers: Vec<Header<'a>>,
    pub body: &'a [u8],
}

impl<'a> Request<'a> {
    pub fn parse(_input: &'a [u8]) -> Result<Self, ProtoError> {
        // TODO: parse HTTP/1.1 request line, headers, and body without copying
        todo!("parse HTTP request")
    }

    pub fn header(&self, _name: &str) -> Option<&str> {
        // TODO: case-insensitive header lookup
        todo!("lookup header")
    }
}
