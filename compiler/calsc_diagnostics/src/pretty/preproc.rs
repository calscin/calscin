use std::path::Path;

use crate::pretty::parts::{EmptyPadding, PrettiedDiagnostic, Snippet, Text};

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
    AnnotatedSnippet(&'a Snippet<'a>),
    Padding(EmptyPadding),
}
