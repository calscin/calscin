//!
//! Definitions for diagnostic spans. Spans represent positions of diagnostics (whether that be an entire file, a single line, or a small char).
//!

use std::path::Path;

use crate::span::pos2::SpanPositionBounds;

pub mod pos;

#[deprecated = "Replaced with less heavy pos"]
pub mod pos2;

#[derive(Clone, Debug)]
pub enum SpanContentSource<'a> {
    File(&'a Path),
    Content(&'a str),
}

#[derive(Clone, Debug)]
pub struct Span<'source> {
    source: SpanContentSource<'source>,
    bounds: SpanPositionBounds,
}

impl<'source> Span<'source> {
    #[inline]
    pub const fn new(
        source: SpanContentSource<'source>,
        bounds: SpanPositionBounds,
    ) -> Span<'source> {
        Self { source, bounds }
    }

    #[inline]
    pub const fn new_file(path: &'source Path, bounds: SpanPositionBounds) -> Span<'source> {
        Self {
            bounds,
            source: SpanContentSource::File(path),
        }
    }

    #[inline]
    pub const fn bounds(&self) -> &SpanPositionBounds {
        &self.bounds
    }

    #[inline]
    pub const fn source(&'source self) -> &'source SpanContentSource<'source> {
        &self.source
    }
}
