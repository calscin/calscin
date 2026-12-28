//!
//! Preprocessing that goes before rendering to prepare the data and
//! compute some metadata.
//!

use std::{cmp, path::Path};

use crate::pretty::{
    PrettyEmitter,
    lines::{AnnotatedLineInfo, PrettiedEmitSourceMap},
    parts::{EmptyPadding, Part, PrettiedDiagnostic, Snippet, Text},
};

/// The final preprocessed struct output.
pub(crate) struct Preprocessed<'a> {
    /// The maximum length of a length.
    pub(crate) max_line_num: Option<usize>,

    /// The primary span's file path.
    #[allow(unused)] // MAYBE: Remove this field if we truly have no use for it.
    pub(crate) primary_path: Option<&'a Path>,

    /// All preprocessed prettied diagnostics.
    pub(crate) prettieds: Vec<PreprocPrettied<'a>>,
}

/// A preprocessed [`PrettiedDiagnostic`].
pub(crate) struct PreprocPrettied<'a> {
    /// Reference to the original diagnostic.
    pub(crate) diag: &'a PrettiedDiagnostic<'a>,

    /// The primary file path of the diagnostic.
    pub(crate) primary_path: Option<&'a Path>,

    /// The maximum depth of this diagnostic.
    pub(crate) max_depth: usize,

    /// The parts contained within such diagnostic.
    pub(crate) parts: Vec<PreprocPart<'a>>,
}

/// The preprocessed formatting parts.
pub(crate) enum PreprocPart<'a> {
    Text(&'a Text<'a>),
    AnnotatedSnippet(&'a Snippet<'a>, Vec<AnnotatedLineInfo<'a>>),
    Padding(EmptyPadding),
}

impl Preprocessed<'_> {
    /// Performs preprocessing onto the given [`PrettiedDiagnostic`] collection.
    ///
    /// This might get reworked to use iterators to avoid extra allocations using [`Vec`] for instance.
    ///
    pub(crate) fn preprocess<'a>(
        diags: &'a [PrettiedDiagnostic<'a>],
        emit: &'a PrettyEmitter<'a>,
    ) -> Preprocessed<'a> {
        let mut max_line_num = None;
        let mut global_primary_path = None;

        let mut prettieds: Vec<PreprocPrettied<'a>> = vec![];

        for prettied in diags {
            let mut parts = Vec::with_capacity(prettied.parts.len());
            let mut primary_part = None;
            let mut max_depth = 0;

            for part in &prettied.parts {
                match part {
                    Part::Text(text) => parts.push(PreprocPart::Text(text)),
                    Part::AnnotatedSnippet(snippet) => {
                        let source_file = match emit.ctx.spans.file(snippet.source_fidx) {
                            Some(file) => file,
                            None => continue, // We skip this element since it wasn't a file that doesn't exist??
                        };

                        let (depth, annotated_lines) = source_file.annot_lines(
                            snippet.annotations.clone(),
                            emit,
                            snippet.fold,
                        );

                        if snippet.number_lines {
                            max_line_num = Some(cmp::max(
                                snippet.line_start.inner() as usize + newline_count(snippet.source),
                                max_line_num.unwrap_or(0),
                            ))
                        }

                        if primary_part.is_none() {
                            primary_part = snippet.path;
                        }

                        if global_primary_path.is_none() {
                            global_primary_path = snippet.path;
                        }

                        max_depth = max_depth.max(depth);
                        parts.push(PreprocPart::AnnotatedSnippet(snippet, annotated_lines))
                    }
                    Part::Padding(padding) => parts.push(PreprocPart::Padding(padding.clone())),
                }
            }

            prettieds.push(PreprocPrettied {
                diag: prettied,
                primary_path: primary_part,
                max_depth,
                parts,
            })
        }

        Preprocessed {
            max_line_num,
            primary_path: global_primary_path,
            prettieds,
        }
    }
}

fn newline_count(body: &str) -> usize {
    body.lines().count().saturating_sub(1)
}
