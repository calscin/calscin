//!
//! Span related definitions that are used within diagnostics directly.
//!

use crate::span::Span;

#[derive(Debug, Default)]
pub struct DiagSpans<'source> {
    pub(crate) primary_spans: Vec<Span<'source>>,
    pub(crate) labelled_spans: Vec<(Span<'source>, String)>,
    pub(crate) other_spans: Vec<Span<'source>>,
}

impl<'source> DiagSpans<'source> {
    #[inline]
    pub const fn new() -> DiagSpans<'source> {
        Self {
            primary_spans: vec![],
            labelled_spans: vec![],
            other_spans: vec![],
        }
    }

    pub fn from_span(primary_span: Span<'source>) -> DiagSpans<'source> {
        Self {
            primary_spans: vec![primary_span],
            labelled_spans: vec![],
            other_spans: vec![],
        }
    }
}
