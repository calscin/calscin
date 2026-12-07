use std::{collections::HashMap, path::Path, range::Range};

use calsc_span::{BytePos, SourceMapFileIdx, SpannedSource};

use crate::{
    Category, Diagnostic, DiagnosticCode,
    diags::{
        DiagnosticMessage,
        spans::{DiagnosticSpans, SpanWithLabel},
    },
    pretty::{PrettyEmitter, rendering::ANONYMIZED_LINE_NUM},
};

#[derive(Debug)]
pub struct PrettiedDiagnostic<'a> {
    pub(crate) title: Title<'a>,
    pub(crate) primary_cat: Category,
    pub(crate) parts: Vec<Part<'a>>,
}

#[derive(Debug, Clone)]
pub enum Part<'a> {
    Text(Text<'a>),
    AnnotatedSnippet(Snippet<'a>),
    Padding(EmptyPadding),
}

#[derive(Debug, Clone)]
pub struct EmptyPadding;

#[derive(Debug, Clone)]
pub struct Title<'a> {
    pub(crate) code: DiagnosticCode,
    pub(crate) text: &'a str,
    pub(crate) is_primary: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TitleStyle {
    Primary,
    Secondary,
    Message,
}

#[derive(Debug)]
pub struct Origin<'a> {
    pub(crate) path: Option<&'a Path>,
    pub(crate) section: Option<&'a str>,
    pub(crate) line: Option<usize>,
    pub(crate) char_column: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Text<'a> {
    pub(crate) category: Category,
    pub(crate) text: &'a str,
}

#[derive(Debug, Clone)]
pub struct Snippet<'a> {
    pub(crate) path: Option<&'a Path>,
    pub(crate) source_fidx: SourceMapFileIdx,
    pub(crate) line_start: BytePos,
    pub(crate) source: &'a str,
    pub(crate) annotations: Vec<Annotation<'a>>,
    pub(crate) number_lines: bool,
    pub(crate) fold: bool,
}

#[derive(Debug, Clone)]
pub struct Annotation<'a> {
    pub(crate) span: Range<BytePos>,
    pub(crate) label: Option<&'a str>,
    pub(crate) kind: AnnotationKind,
    pub(crate) highlight: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AnnotationKind {
    Primary,
    Secondary,
    Visible,
}

impl AnnotationKind {
    pub fn is_primary(&self) -> bool {
        matches!(self, Self::Primary)
    }

    pub fn is_secondary(&self) -> bool {
        matches!(self, Self::Secondary)
    }

    pub fn is_visible(&self) -> bool {
        matches!(self, Self::Visible)
    }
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
    pub const fn new(text: &'a str, category: Category) -> Text<'a> {
        Self { category, text }
    }

    pub fn from_diag_message(message: &'a DiagnosticMessage) -> Text<'a> {
        Self {
            category: message.1.clone(),
            text: &message.0,
        }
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
        fidx: SourceMapFileIdx,
        source: &'a str,
        number_lines: bool,
        fold: bool,
    ) -> Snippet<'a> {
        Self {
            path,
            line_start,
            source_fidx: fidx,
            source,
            annotations: vec![],
            number_lines,
            fold,
        }
    }

    pub fn append_annotation(&mut self, annotation: Annotation<'a>) {
        self.annotations.push(annotation);
    }

    pub fn from_diag_spans(
        spans: &'a DiagnosticSpans,
        emit: &PrettyEmitter<'a>,
    ) -> HashMap<SourceMapFileIdx, Snippet<'a>> {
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
            let mut snippet = Snippet::new(path, 1.into(), primary_span.source, source, true, true);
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

                let mut snippet =
                    Snippet::new(path, 1.into(), span_wl.span.source, source, true, true);
                snippet.append_annotation(annotation);

                map.insert(span_wl.span.source, snippet);
            }
        }

        map
    }

    pub(crate) fn to_origin(&'a self) -> Option<Origin<'a>> {
        if self.path.is_none() {
            return None;
        }

        Some(Origin {
            path: self.path.clone(),
            section: None,
            line: None,
            char_column: None,
        })
    }
}

impl<'a> PrettiedDiagnostic<'a> {
    pub const fn new(title: Title<'a>, category: Category) -> PrettiedDiagnostic<'a> {
        Self {
            title,
            primary_cat: category,
            parts: vec![],
        }
    }

    pub fn append_part(&mut self, part: Part<'a>) {
        self.parts.push(part);
    }

    pub fn from_diagnostic(
        diag: &'a Diagnostic,
        emit: &PrettyEmitter<'a>,
    ) -> PrettiedDiagnostic<'a> {
        let title = Title::from_diagnostic(diag);
        let primary_category = diag.code.category.clone();
        let mut snippet_map = Snippet::from_diag_spans(&diag.spans, emit);

        let mut parts: Vec<Part<'a>> = Vec::with_capacity(snippet_map.len() + diag.messages.len());

        snippet_map.drain().for_each(|entry| {
            parts.push(Part::AnnotatedSnippet(entry.1));
        });

        for message in &diag.messages {
            parts.push(Part::Text(Text::from_diag_message(message)))
        }

        PrettiedDiagnostic {
            title,
            primary_cat: primary_category,
            parts,
        }
    }
}

impl Origin<'_> {
    pub fn format(&self, anon_line_nums: bool) -> String {
        use core::fmt::Write;

        let mut buffer = String::new();

        if let Some(path) = self.path {
            write!(&mut buffer, "{}", path.display()).unwrap();
        }

        if let Some(section) = self.section {
            if !buffer.is_empty() {
                buffer.push(';');
            }
            buffer.push_str(section);
        }

        if let Some(line) = self.line {
            buffer.push(':');

            if anon_line_nums {
                buffer.push_str(ANONYMIZED_LINE_NUM);
            } else {
                write!(&mut buffer, "{line}").unwrap();
            }

            if let Some(col) = self.char_column {
                write!(&mut buffer, ":{col}").unwrap();
            }
        }

        buffer
    }
}
