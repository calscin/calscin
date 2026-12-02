//!
//! Crate containing the spanning system of the Calscin compiler!
//!
//! For more informations about Spans, check out [`span`].
//!
//!

#![warn(missing_docs)]

use std::ops::{Add, Deref, Sub};

pub use span::Span;

use crate::map::SourceMap;

pub mod file;
pub mod map;
pub mod span;

#[derive(Debug)]
pub struct SpanContext {
    pub source_map: SourceMap,
}

/// Represents a position in terms of *byte indices*.
/// This is usually used with `Span`. Underneath, it has the capacity of a
/// [`u32`].
///
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct BytePos(pub(crate) u32);

impl SpanContext {
    #[inline]
    pub const fn new() -> SpanContext {
        Self {
            source_map: SourceMap::new(),
        }
    }
}

impl Add for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn add(self, rhs: Self) -> BytePos {
        Self(self.0 + rhs.0)
    }
}

impl Add<u32> for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn add(self, rhs: u32) -> BytePos {
        Self(self.0 + rhs)
    }
}

impl Sub for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl Sub<u32> for BytePos {
    type Output = BytePos;

    #[inline(always)]
    fn sub(self, rhs: u32) -> Self::Output {
        Self(self.0 - rhs)
    }
}

impl Deref for BytePos {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<u32> for BytePos {
    fn from(value: u32) -> Self {
        Self(value)
    }
}
