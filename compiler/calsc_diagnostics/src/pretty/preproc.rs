use std::{cmp, path::Path};

use crate::pretty::{
    PrettyEmitter,
    lines::{AnnotatedLineInfo, PrettiedEmitSourceMap},
    parts::{EmptyPadding, Part, PrettiedDiagnostic, Snippet, Text},
};

pub(crate) struct Preprocessed<'a> {
    pub(crate) max_line_num: Option<usize>,
    pub(crate) prettied: PreprocPrettied<'a>,
}

pub(crate) struct PreprocPrettied<'a> {
    pub(crate) diag: &'a PrettiedDiagnostic<'a>,
    pub(crate) primary_path: Option<&'a Path>,
    pub(crate) max_depth: usize,
}

pub(crate) enum PreprocPart<'a> {
    Text(&'a Text<'a>),
    AnnotatedSnippet(&'a Snippet<'a>, Vec<AnnotatedLineInfo<'a>>),
    Padding(EmptyPadding),
}

impl Preprocessed<'_> {
    pub(crate) fn preprocess<'a>(
        prettied: &'a PrettiedDiagnostic<'a>,
        emit: &PrettyEmitter<'a>,
    ) -> Preprocessed<'a> {
        let mut max_line_num = None;

        let mut parts = Vec::with_capacity(prettied.parts.len());
        let mut primary_part = None;
        let mut max_depth = 0;

        for part in &prettied.parts {
            match part {
                Part::Text(text) => parts.push(PreprocPart::Text(text)),
                Part::AnnotatedSnippet(snippet) => {
                    let source_file = emit.ctx.spans.source_map.file(snippet.source_fidx);
                    let (depth, annotated_lines) =
                        source_file.annot_lines(snippet.annotations.clone(), emit);

                    if snippet.number_lines {
                        max_line_num = Some(cmp::max(
                            snippet.line_start.inner() as usize + newline_count(snippet.source),
                            max_line_num.unwrap_or(0),
                        ))
                    }

                    if primary_part.is_none() {
                        primary_part = snippet.path;
                    }

                    max_depth = max_depth.max(depth);
                    parts.push(PreprocPart::AnnotatedSnippet(snippet, annotated_lines))
                }
                Part::Padding(padding) => parts.push(PreprocPart::Padding(padding.clone())),
            }
        }

        Preprocessed {
            max_line_num,
            prettied: PreprocPrettied {
                diag: prettied,
                primary_path: primary_part,
                max_depth,
            },
        }
    }
}

fn newline_count(body: &str) -> usize {
    body.lines().count().saturating_sub(1)
}
