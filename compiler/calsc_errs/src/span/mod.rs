//!
//! Definitions for diagnostic spans. Spans represent positions of diagnostics (whether that be an entire file, a single line, or a small char).
//!

use std::path::Path;

use crate::span::pos::SpanPosition;

pub mod pos;

#[derive(Clone, Debug)]
pub enum SpanContentSource<'a> {
    File(&'a Path),
    Content(&'a str),
}

#[derive(Clone, Debug)]
pub struct Span<'source> {
    source: SpanContentSource<'source>,
    bounds: SpanPosition,
}

impl<'source> Span<'source> {
    #[inline]
    pub const fn new(source: SpanContentSource<'source>, bounds: SpanPosition) -> Span<'source> {
        Self { source, bounds }
    }

    #[inline]
    pub const fn new_file(path: &'source Path, bounds: SpanPosition) -> Span<'source> {
        Self {
            bounds,
            source: SpanContentSource::File(path),
        }
    }

    #[inline]
    pub const fn bounds(&self) -> &SpanPosition {
        &self.bounds
    }

    #[inline]
    pub const fn source(&'source self) -> &'source SpanContentSource<'source> {
        &self.source
    }
}
