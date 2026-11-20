//!
//! Span related definitions that are used within diagnostics directly.
//!

use crate::span::{LabelledSpan, Span};

#[derive(Debug, Default)]
pub struct DiagSpans<'source> {
    pub(crate) primary_spans: Vec<Span<'source>>,
    pub(crate) labelled_spans: Vec<LabelledSpan<'source>>,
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

    pub fn from_spans(mut primary_spans: Vec<Span<'source>>) -> DiagSpans<'source> {
        primary_spans.sort_by_key(|span| span.pos().get_region());
        Self {
            primary_spans,
            labelled_spans: vec![],
            other_spans: vec![],
        }
    }

    pub fn push_primary_span(&mut self, span: Span<'source>) {
        self.primary_spans.push(span);
    }

    pub fn push_labelled_span(&mut self, span: LabelledSpan<'source>) {
        self.labelled_spans.push(span)
    }

    pub fn push_other_span(&mut self, span: Span<'source>) {
        self.other_spans.push(span);
    }

    pub fn primary_spans(&self) -> &[Span<'source>] {
        &self.primary_spans
    }

    pub fn labelled_spans(&self) -> &[LabelledSpan<'source>] {
        &self.labelled_spans
    }

    pub fn other_spans(&self) -> &[Span<'source>] {
        &self.other_spans
    }
}
