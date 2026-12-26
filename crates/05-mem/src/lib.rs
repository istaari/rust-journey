//! Isolated `unsafe` systems crate: `MaybeUninit` ring buffer, byte arena, `#[repr(C)]` header,
//! and POSIX `mmap` wrapper.
//!
//! When implementing `unsafe` blocks, add `#[allow(unsafe_code)]` locally and document invariants
//! with `// SAFETY: ...` comments.

pub mod arena;
pub mod header;
pub mod mmap;
pub mod ring;
