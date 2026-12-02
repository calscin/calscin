use calsc_span::SpannedSource;

#[derive(Debug, Clone)]
pub struct SpanWithLabel {
    pub span: SpannedSource,
    pub label: String,
}

#[derive(Debug, Default)]
pub struct DiagnosticSpans {
    pub(crate) primary_spans: Vec<SpannedSource>,
    pub(crate) spans_with_label: Vec<SpanWithLabel>,
}

impl DiagnosticSpans {
    #[inline]
    pub const fn new() -> DiagnosticSpans {
        Self {
            primary_spans: vec![],
            spans_with_label: vec![],
        }
    }

    #[inline]
    pub fn push_primary(&mut self, span: SpannedSource) {
        self.primary_spans.push(span);
    }

    #[inline]
    pub fn push_with_label(&mut self, span: SpanWithLabel) {
        self.spans_with_label.push(span);
    }

    #[inline]
    pub fn primary_spans(&self) -> &[SpannedSource] {
        &self.primary_spans
    }

    #[inline]
    pub fn spans_with_labels(&self) -> &[SpanWithLabel] {
        &self.spans_with_label
    }
}
