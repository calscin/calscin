use std::{collections::HashMap, path::Path, range::Range};

use calsc_span::{BytePos, SourceMapFileIdx, SpannedSource};

use crate::{
    Diagnostic, DiagnosticCode,
    diags::{
        MsgCategory,
        spans::{DiagnosticSpans, SpanWithLabel},
    },
    pretty::PrettyEmitter,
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

pub struct Snippet<'a> {
    pub(crate) path: Option<&'a Path>,
    pub(crate) line_start: BytePos,
    pub(crate) source: &'a str,
    pub(crate) annotations: Vec<Annotation<'a>>,
    pub(crate) number_lines: bool,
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

impl<'a> Snippet<'a> {
    pub fn new(
        path: Option<&'a Path>,
        line_start: BytePos,
        source: &'a str,
        number_lines: bool,
    ) -> Snippet<'a> {
        Self {
            path,
            line_start,
            source,
            annotations: vec![],
            number_lines,
        }
    }

    pub fn append_annotation(&mut self, annotation: Annotation<'a>) {
        self.annotations.push(annotation);
    }

    pub fn from_diag_spans(
        spans: &'a DiagnosticSpans,
        emit: &PrettyEmitter<'a>,
    ) -> Vec<Snippet<'a>> {
        let mut map: HashMap<SourceMapFileIdx, Snippet<'a>> = HashMap::new();

        for primary_span in &spans.primary_spans {
            if let Some(snippet_ref) = map.get_mut(&primary_span.source) {
                snippet_ref.append_annotation(Annotation::from_primary_span(primary_span));

                // We do not make multiple snippets for a single file for now.
                continue;
            }

            let file = emit.ctx.spans.source_map.file(primary_span.source);

            let path: Option<&Path> = file.name.as_ref().and_then(|p| Some(p.as_path()));
            let source = &file.contents;

            // We first create the snippet
            let mut snippet = Snippet::new(path, 1.into(), source, true);
            let primary_annotation = Annotation::from_primary_span(primary_span);

            // And then add the primary annotation
            snippet.append_annotation(primary_annotation);

            map.insert(primary_span.source, snippet);
        }

        for span_wl in &spans.spans_with_label {
            let annotation = Annotation::from_span_with_label(span_wl);

            if let Some(snippet_ref) = map.get_mut(&span_wl.span.source) {
                snippet_ref.append_annotation(annotation);
            } else {
                let file = emit.ctx.spans.source_map.file(span_wl.span.source);

                let path = file.name.as_ref().and_then(|p| Some(p.as_path()));
                let source = &file.contents;

                let mut snippet = Snippet::new(path, 1.into(), source, true);
                snippet.append_annotation(annotation);

                map.insert(span_wl.span.source, snippet);
            }
        }

        map.drain().map(|entry| entry.1).collect()
    }
}
