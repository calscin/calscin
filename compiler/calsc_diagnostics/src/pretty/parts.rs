use std::range::Range;

use calsc_span::{BytePos, SpannedSource};

use crate::{
    Diagnostic, DiagnosticCode,
    diags::{MsgCategory, spans::SpanWithLabel},
};

#[derive(Debug, Clone)]
pub struct Title<'a> {
    pub(crate) code: DiagnosticCode,
    pub(crate) text: &'a str,
    pub(crate) is_primary: bool,
}

#[derive(Debug, Clone)]
pub struct Text<'a> {
    pub(crate) category: MsgCategory,
    pub(crate) text: &'a str,
}

pub struct Annotation<'a> {
    pub(crate) span: Range<BytePos>,
    pub(crate) label: Option<&'a str>,
    pub(crate) kind: AnnotationKind,
    pub(crate) highlight: bool,
}

pub enum AnnotationKind {
    Primary,
    Secondary,
    Visible,
}

impl<'a> Title<'a> {
    #[inline]
    pub const fn new(code: DiagnosticCode, text: &'a str, is_primary: bool) -> Title<'a> {
        Self {
            code,
            text,
            is_primary,
        }
    }

    #[inline]
    pub fn from_diagnostic(diag: &'a Diagnostic) -> Title<'a> {
        Self {
            code: diag.code.clone(),
            text: &diag.name,
            is_primary: true,
        }
    }
}

impl<'a> Text<'a> {
    #[inline]
    pub const fn new(text: &'a str, category: MsgCategory) -> Text<'a> {
        Self { category, text }
    }
}

impl<'a> Annotation<'a> {
    #[inline]
    pub const fn new(
        span: Range<BytePos>,
        label: Option<&'a str>,
        kind: AnnotationKind,
        highlight: bool,
    ) -> Annotation<'a> {
        Self {
            span,
            label,
            kind,
            highlight,
        }
    }

    #[inline]
    pub fn from_span_with_label(span: &'a SpanWithLabel) -> Annotation<'a> {
        let start = span.span.span.start();
        let end = span.span.span.end();

        Self {
            span: Range { start, end },
            label: Some(&span.label),
            kind: AnnotationKind::Secondary,
            highlight: true,
        }
    }

    pub fn from_primary_span(span: &'a SpannedSource) -> Annotation<'a> {
        let start = span.span.start();
        let end = span.span.end();

        Self {
            span: Range { start, end },
            label: None,
            kind: AnnotationKind::Primary,
            highlight: true,
        }
    }

    pub fn from_other_span(span: &'a SpannedSource, kind: AnnotationKind) -> Annotation<'a> {
        let start = span.span.start();
        let end = span.span.end();

        Self {
            span: Range { start, end },
            label: None,
            kind,
            highlight: true,
        }
    }
}
