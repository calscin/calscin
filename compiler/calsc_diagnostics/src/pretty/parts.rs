//!
//! Definitions for formatting parts used within rendering.
//!
//! Parts are used to decompose a concrete [`Diagnostic`] into
//! *simple* parts to make rendering cleaner.
//!
//! Significant parts are:
//! - [`Title`]
//! - [`Text`]
//! - [`Snippet`]
//!
//! See also:
//! - [`Annotation`]
//! - [`Origin`]
//!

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

/// The direct representation of an [`Diagnostic`] but decomposed
/// with parts.
///
/// The `'a` lifetime refers to the lifetime of the original [`Diagnostic`]
/// since this holds references to values such as strings.
///
#[derive(Debug)]
pub struct PrettiedDiagnostic<'a> {
    pub(crate) title: Title<'a>,
    pub(crate) primary_cat: Category,
    pub(crate) parts: Vec<Part<'a>>,
}

/// The formatting parts used for rendering.
#[derive(Debug, Clone)]
pub enum Part<'a> {
    /// Represents a text message like `info: hai`
    Text(Text<'a>),

    /// Represents an annotated snippet.
    /// Annotated snippets are simply code blocks with annotations.
    AnnotatedSnippet(Snippet<'a>),

    /// Represents a given padding.
    Padding(EmptyPadding),
}

/// A simple, empty padding.
#[derive(Debug, Clone)]
pub struct EmptyPadding;

/// Represents the main title of a [`PrettiedDiagnostic`] for example.
///
/// Such a title contains a [`DiagnosticCode`], the text value of the message
/// and a type (it being primary or not).
///
#[derive(Debug, Clone)]
pub struct Title<'a> {
    pub(crate) code: DiagnosticCode,
    pub(crate) text: &'a str,
    pub(crate) is_primary: bool,
}

/// The rendering style that should be applied to the given [`Title`].
#[derive(Debug, Clone, PartialEq)]
pub enum TitleStyle {
    /// The title is treated as the most important title.
    Primary,

    /// The title is treated as a *secondary* title.
    Secondary,

    /// The title is treated as a simple message.
    Message,
}

/// Represents the origin / *source* of the cause of a [`Diagnostic`].
///
/// These are for example used for the rendering of parts like
/// ` --> example.txt:2:28`
///
#[derive(Debug)]
pub struct Origin<'a> {
    /// The file path of the cause.
    pub(crate) path: Option<&'a Path>,

    /// Potentially the *content region* the Diagnostic happened into.
    /// Based on spans.
    pub(crate) section: Option<&'a str>,

    /// The line indice the diagnostic happened on.
    pub(crate) line: Option<usize>,

    /// The column indice the diagnostic happened on.
    pub(crate) char_column: Option<usize>,
}

/// Represents a simple message like `info: hai`.
#[derive(Debug, Clone)]
pub struct Text<'a> {
    /// The category / kind of the text.
    /// A text shouldn't generally be associated to levels.
    pub(crate) category: Category,

    /// The raw text value.
    pub(crate) text: &'a str,
}

/// Represents an annotated snippet / codeblock.
#[derive(Debug, Clone)]
pub struct Snippet<'a> {
    /// The file path of the codeblock.
    pub(crate) path: Option<&'a Path>,

    /// The [`SourceMapFileIdx`] corresponding to the file within the Source Map
    /// used to create such [`Diagnostic`] and therefore the snippet.
    pub(crate) source_fidx: SourceMapFileIdx,

    /// The byte indice of the line starting indice.
    pub(crate) line_start: BytePos,

    /// The source as a raw string.
    /// This is a reference to the Source File.
    pub(crate) source: &'a str,

    /// The annotations contained within such Snippets.
    pub(crate) annotations: Vec<Annotation<'a>>,

    /// Determines if the line numbers (even if anonymized) should be rendered.
    pub(crate) number_lines: bool,

    /// Determines if the Snippet should perform folding.
    /// Folding is removing lines that aren't used for anything and
    /// *aren't used for anything* within the Diagnostic.
    ///
    /// A normal Snippet should fold.
    ///
    pub(crate) fold: bool,
}

/// Represents an annotation within a [`Snippet`].
#[derive(Debug, Clone)]
pub struct Annotation<'a> {
    pub(crate) span: Range<BytePos>,
    pub(crate) label: Option<&'a str>,
    pub(crate) kind: AnnotationKind,
    pub(crate) highlight: bool,
}

/// The rendering type of an [`Annotation`].
#[derive(Debug, Clone, PartialEq)]
pub enum AnnotationKind {
    /// Annotation is treated as very important.
    Primary,

    /// Annotation is considered context.
    Secondary,

    /// This doesn't actually display anything annotation-wise and
    /// just forces the span to be displayed within the rendering.
    Visible,
}

impl AnnotationKind {
    /// Checks if the kind is [`Self::Primary`].
    pub fn is_primary(&self) -> bool {
        matches!(self, Self::Primary)
    }

    /// Checks if the kind is [`Self::Secondary`].
    pub fn is_secondary(&self) -> bool {
        matches!(self, Self::Secondary)
    }

    /// Checks if the kind is [`Self::Visible`].
    pub fn is_visible(&self) -> bool {
        matches!(self, Self::Visible)
    }
}

impl<'a> Title<'a> {
    /// Creates a new [`Title`] given the new `code`, `text` and potentially being a primary title with `is_primary`.
    #[inline]
    pub const fn new(code: DiagnosticCode, text: &'a str, is_primary: bool) -> Title<'a> {
        Self {
            code,
            text,
            is_primary,
        }
    }

    /// Obtains matching [`Title`] from a given [`Diagnostic`].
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
    /// Creates a new [`Text`] based on the given `text` and given `category`.
    #[inline]
    pub const fn new(text: &'a str, category: Category) -> Text<'a> {
        Self { category, text }
    }

    /// Converts a [`DiagnosticMessage`] into a matching [`Text`].
    pub fn from_diag_message(message: &'a DiagnosticMessage) -> Text<'a> {
        Self {
            category: message.1.clone(),
            text: &message.0,
        }
    }
}

impl<'a> Annotation<'a> {
    /// Creates a new [`Annotation`] from the range `span`, giving it an optional `label` with the
    /// provided `kind` making it potentially highlight stuff on the [`Snippet`] with `highlight`.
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

    /// Converts a [`SpanWithLabel`] to an [`Annotation`].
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

    /// Converts a [`SpannedSource`] to an [`Annotation`].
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

    /// Converts a [`SpannedSource`] to an [`Annotation`] with the given [`AnnotationKind].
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
    /// Creates a new [`Snippet`] without any annotations.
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

    /// Appends the given `annotation` into the [`Snippet`].
    pub fn append_annotation(&mut self, annotation: Annotation<'a>) {
        self.annotations.push(annotation);
    }

    /// Converts [`DiagnosticSpans`] into a [`Snippet`] map.
    pub fn from_diag_spans(
        spans: &'a DiagnosticSpans,
        emit: &'a PrettyEmitter<'a>,
    ) -> HashMap<SourceMapFileIdx, Snippet<'a>> {
        let mut map: HashMap<SourceMapFileIdx, Snippet<'a>> = HashMap::new();

        for primary_span in &spans.primary_spans {
            if let Some(snippet_ref) = map.get_mut(&primary_span.source) {
                snippet_ref.append_annotation(Annotation::from_primary_span(primary_span));

                // We do not make multiple snippets for a single file for now.
                continue;
            }

            let file = match emit.ctx.spans.file(primary_span.source) {
                Some(file) => file,
                None => continue, // We skip this file since it doesn't exist for some reason??
            };

            let path: Option<&Path> = file.name.as_deref();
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
                let file = match emit.ctx.spans.file(span_wl.span.source) {
                    Some(file) => file,
                    None => continue, // We skip this file since it doesn't exist for some reason??
                };

                let path: Option<&Path> = file.name.as_deref();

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
        Some(Origin {
            path: Some(self.path?),
            section: None,
            line: None,
            char_column: None,
        })
    }
}

impl<'a> PrettiedDiagnostic<'a> {
    /// Creates a new [`PrettiedDiagnostic`] given the `title` and `category`.
    pub const fn new(title: Title<'a>, category: Category) -> PrettiedDiagnostic<'a> {
        Self {
            title,
            primary_cat: category,
            parts: vec![],
        }
    }

    /// Appends the given `part` to the [`PrettiedDiagnostic`].
    pub fn append_part(&mut self, part: Part<'a>) {
        self.parts.push(part);
    }

    /// Converts a [`Diagnostic`] into a [`PrettiedDiagnostic`].
    pub fn from_diagnostic(
        diag: &'a Diagnostic,
        emit: &'a PrettyEmitter<'a>,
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

        for child in &diag.children {
            let mut child_snippet_map = Snippet::from_diag_spans(&child.spans, emit);

            child_snippet_map
                .drain()
                .for_each(|entry| parts.push(Part::AnnotatedSnippet(entry.1)));

            for message in &child.messages {
                parts.push(Part::Text(Text::from_diag_message(message)))
            }
        }

        PrettiedDiagnostic {
            title,
            primary_cat: primary_category,
            parts,
        }
    }
}

impl Origin<'_> {
    /// Formats the given [`Origin`] into a readable String.
    /// This might get replaced to use an [`std::fmt::Formatter`].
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
