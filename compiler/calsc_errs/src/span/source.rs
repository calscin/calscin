//!
//! Definitions related to sourcing spans.
//!

use std::path::Path;

use crate::span::Span;

/// The content source of a [`Span`].
///
/// This source should be stored on high levels rather than a *per-node* approach.
///
#[derive(Debug, Clone)]
pub enum SpanSource<'contents> {
    /// Represents content that come from a given file.
    File(&'contents Path),

    /// Represents content that come from a string.
    InlinedCode(&'contents str),
}

#[derive(Debug, Clone)]
pub struct SourcedSpan<'source> {
    pub span: Span,
    pub source: SpanSource<'source>,
}

impl<'source> SourcedSpan<'source> {
    #[inline]
    pub const fn new(span: Span, source: SpanSource<'source>) -> Self {
        Self { span, source }
    }
}
