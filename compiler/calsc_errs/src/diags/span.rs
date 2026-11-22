//!
//! Span related definitions that are used within diagnostics directly.
//!

use crate::span::SourcedSpan;

#[derive(Debug, Clone)]
pub struct LabelledSpan<'span> {
    pub span: SourcedSpan<'span>,
    pub label: String,
}

#[derive(Debug, Default)]
pub struct DiagSpans<'source> {
    pub(crate) primary_spans: Vec<SourcedSpan<'source>>,
    pub(crate) labelled_spans: Vec<LabelledSpan<'source>>,
    pub(crate) other_spans: Vec<SourcedSpan<'source>>,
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

    pub fn from_span(primary_span: SourcedSpan<'source>) -> DiagSpans<'source> {
        Self {
            primary_spans: vec![primary_span],
            labelled_spans: vec![],
            other_spans: vec![],
        }
    }

    pub fn from_spans(mut primary_spans: Vec<SourcedSpan<'source>>) -> DiagSpans<'source> {
        primary_spans.sort_by_key(|span| span.span.start_end());
        Self {
            primary_spans,
            labelled_spans: vec![],
            other_spans: vec![],
        }
    }

    pub fn push_primary_span(&mut self, span: SourcedSpan<'source>) {
        self.primary_spans.push(span);
    }

    pub fn push_labelled_span(&mut self, span: LabelledSpan<'source>) {
        self.labelled_spans.push(span)
    }

    pub fn push_other_span(&mut self, span: SourcedSpan<'source>) {
        self.other_spans.push(span);
    }

    pub fn primary_spans(&self) -> &[SourcedSpan<'source>] {
        &self.primary_spans
    }

    pub fn labelled_spans(&self) -> &[LabelledSpan<'source>] {
        &self.labelled_spans
    }

    pub fn other_spans(&self) -> &[SourcedSpan<'source>] {
        &self.other_spans
    }
}
