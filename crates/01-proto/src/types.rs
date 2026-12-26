use std::borrow::Cow;
use std::fmt;

use crate::error::ProtoError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Method {
    Get,
    Post,
    Put,
    Delete,
    Head,
    Options,
}

impl TryFrom<&str> for Method {
    type Error = ProtoError;

    fn try_from(_value: &str) -> Result<Self, Self::Error> {
        // TODO: parse HTTP method token
        todo!("parse HTTP method")
    }
}

impl fmt::Display for Method {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: format HTTP method
        todo!("format HTTP method")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    Http10,
    Http11,
}

impl TryFrom<&str> for Version {
    type Error = ProtoError;

    fn try_from(_value: &str) -> Result<Self, Self::Error> {
        // TODO: parse HTTP version token
        todo!("parse HTTP version")
    }
}

impl fmt::Display for Version {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // TODO: format HTTP version
        todo!("format HTTP version")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusCode(pub u16);

impl StatusCode {
    pub const OK: Self = Self(200);
    pub const BAD_REQUEST: Self = Self(400);
    pub const NOT_FOUND: Self = Self(404);
    pub const TOO_MANY_REQUESTS: Self = Self(429);
    pub const INTERNAL_SERVER_ERROR: Self = Self(500);
    pub const BAD_GATEWAY: Self = Self(502);

    pub fn reason_phrase(self) -> &'static str {
        // TODO: map status code to standard reason phrase
        todo!("status reason phrase")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header<'a> {
    pub name: Cow<'a, str>,
    pub value: Cow<'a, str>,
}
