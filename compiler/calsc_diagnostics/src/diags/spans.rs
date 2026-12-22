//!
//! Definitions related to spans within the Diagnostics.
//!

use calsc_span::SpannedSource;

/// Represents a Span that has a label.
#[derive(Debug, Clone)]
pub struct SpanWithLabel {
    /// The actual span (with a source).
    pub span: SpannedSource,

    /// The label
    pub label: String,
}

/// The container of Spans within a Diagnostic and child Diagnostic.
#[derive(Debug, Default)]
pub struct DiagnosticSpans {
    pub(crate) primary_spans: Vec<SpannedSource>,
    pub(crate) spans_with_label: Vec<SpanWithLabel>,
}

impl DiagnosticSpans {
    /// Creates an empty [`DiagnosticSpans`].
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::diags::spans::DiagnosticSpans;
    ///
    /// let spans: DiagnosticSpans = DiagnosticSpans::new();
    /// ```
    ///
    #[inline]
    pub const fn new() -> DiagnosticSpans {
        Self {
            primary_spans: vec![],
            spans_with_label: vec![],
        }
    }

    /// Pushes a primary Span (of type [`SpannedSource`]) into the Diagnostic Span container.
    ///
    /// # Example
    /// ```dont_run
    /// use calsc_span::{Span, SpannedSource, map::SourceMap, map::SourceMapFileIdx};
    /// use calsc_diagnostics::diags::spans::{DiagnosticSpans, SpannedSource};
    ///
    /// let mut map: SourceMap = SourceMap::new();
    /// let idx: SourceMapFileIdx = map.append_load("helloworld.txt".into())
    ///     .expect("Couldn't load file!");
    ///
    /// let span: Span = Span::new(1, 2).unwrap();
    ///
    /// let mut spans: DiagnosticSpans = DiagnosticSpans::new(SpannedSource::new(span, idx));
    /// ```
    ///
    #[inline]
    pub fn push_primary(&mut self, span: SpannedSource) {
        self.primary_spans.push(span);
    }

    /// Pushes a Span with label (of type [`SpanWithLabel`]) into the Diagnostic Span container.
    ///
    /// # Example
    /// ```dont_run
    /// use calsc_span::{Span, SpannedSource, map::SourceMap, map::SourceMapFileIdx};
    /// use calsc_diagnostics::diags::spans::{DiagnosticSpans, SpannedSource};
    ///
    /// let mut map: SourceMap = SourceMap::new();
    /// let idx: SourceMapFileIdx = map.append_load("helloworld.txt".into())
    ///     .expect("Couldn't load file!");
    ///
    /// let span: SpannedSource = SpannedSource::new(Span::new(1, 2).unwrap(), idx);
    ///
    /// let mut spans: DiagnosticSpans = DiagnosticSpans::new(SpanWithLabel::new(span, "meow".to_string()));
    /// ```
    ///
    #[inline]
    pub fn push_with_label(&mut self, span: SpanWithLabel) {
        self.spans_with_label.push(span);
    }

    /// Obtains the slice of primary spans (of type [`SpannedSource`]) contained within the
    /// Span container.
    ///
    /// ```
    /// use calsc_diagnostics::diags::spans::DiagnosticSpans;
    ///
    /// let spans: DiagnosticSpans = DiagnosticSpans::new();
    /// assert_eq!(spans.primary_spans().len(), 0);
    /// ```
    ///
    #[inline]
    pub fn primary_spans(&self) -> &[SpannedSource] {
        &self.primary_spans
    }

    /// Obtains the slice of spans with labels (of type [`SpanWithLabel`]) contained within the
    /// Span container.
    ///
    /// ```
    /// use calsc_diagnostics::diags::spans::DiagnosticSpans;
    ///
    /// let spans: DiagnosticSpans = DiagnosticSpans::new();
    /// assert_eq!(spans.spans_with_labels().len(), 0);
    /// ```
    ///
    #[inline]
    pub fn spans_with_labels(&self) -> &[SpanWithLabel] {
        &self.spans_with_label
    }
}

impl SpanWithLabel {
    /// Creates a new [`SpanWithLabel`] with the provided `span` and `label`.
    #[inline]
    pub const fn new(span: SpannedSource, label: String) -> SpanWithLabel {
        Self { span, label }
    }
}
