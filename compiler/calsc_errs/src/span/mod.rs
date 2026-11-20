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

/// Represents a fully built span (including source and position).
/// You should only build this upon a diagnostic, only store [`SpanPosition`] within nodes (*like AST nodes*) for performance!
#[derive(Clone, Debug)]
pub struct Span<'source> {
    source: SpanContentSource<'source>,
    pos: SpanPosition,
}

#[derive(Clone, Debug)]
pub struct LabelledSpan<'source> {
    span: Span<'source>,
    message: Option<String>,
}

impl<'source> Span<'source> {
    #[inline]
    pub fn from_file(path: &'source Path, pos: SpanPosition) -> Span<'source> {
        Self {
            source: SpanContentSource::File(path),
            pos,
        }
    }

    #[inline]
    pub const fn from_content(content: &'source str, pos: SpanPosition) -> Span<'source> {
        Self {
            source: SpanContentSource::Content(content),
            pos,
        }
    }

    #[inline]
    pub const fn new(source: SpanContentSource<'source>, pos: SpanPosition) -> Span<'source> {
        Self { source, pos }
    }

    #[inline]
    pub const fn source(&self) -> &SpanContentSource<'source> {
        &self.source
    }

    #[inline]
    pub const fn pos(&self) -> &SpanPosition {
        &self.pos
    }
}
