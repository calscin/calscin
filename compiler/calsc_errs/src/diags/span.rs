//!
//! Span related definitions that are used within diagnostics directly.
//!

use calsc_span::source::SourcedSpan;

#[derive(Debug, Clone)]
pub struct LabelledSpan {
    pub span: SourcedSpan,
    pub label: String,
}

#[derive(Debug, Default)]
pub struct DiagSpans {
    pub(crate) primary_spans: Vec<SourcedSpan>,
    pub(crate) labelled_spans: Vec<LabelledSpan>,
    pub(crate) other_spans: Vec<SourcedSpan>,
}

impl DiagSpans {
    #[inline]
    pub const fn new() -> DiagSpans {
        Self {
            primary_spans: vec![],
            labelled_spans: vec![],
            other_spans: vec![],
        }
    }

    pub fn from_span(primary_span: SourcedSpan) -> DiagSpans {
        Self {
            primary_spans: vec![primary_span],
            labelled_spans: vec![],
            other_spans: vec![],
        }
    }

    pub fn from_spans(mut primary_spans: Vec<SourcedSpan>) -> DiagSpans {
        primary_spans.sort_by_key(|span| span.span.start_end());
        Self {
            primary_spans,
            labelled_spans: vec![],
            other_spans: vec![],
        }
    }

    pub fn push_primary_span(&mut self, span: SourcedSpan) {
        self.primary_spans.push(span);
    }

    pub fn push_labelled_span(&mut self, span: LabelledSpan) {
        self.labelled_spans.push(span)
    }

    pub fn push_other_span(&mut self, span: SourcedSpan) {
        self.other_spans.push(span);
    }

    pub fn primary_spans(&self) -> &[SourcedSpan] {
        &self.primary_spans
    }

    pub fn labelled_spans(&self) -> &[LabelledSpan] {
        &self.labelled_spans
    }

    pub fn other_spans(&self) -> &[SourcedSpan] {
        &self.other_spans
    }
}
