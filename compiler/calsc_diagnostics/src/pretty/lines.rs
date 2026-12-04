use calsc_span::FilePos;

use crate::pretty::parts::AnnotationKind;

pub(crate) enum LineAnnotationType {
    Singleline,
    MultiStart(usize),
    MultiEnd(usize),
    MultiL(usize),
}

pub(crate) struct LineAnnotation<'a> {
    pub start: FilePos,
    pub end: FilePos,
    pub kind: AnnotationKind,
    pub label: Option<&'a str>,
    pub t: LineAnnotationType,
    pub highlight: bool,
}

pub(crate) struct AnnotatedLineInfo<'a> {
    pub(crate) line: &'a str,
    pub(crate) line_index: usize,
    pub(crate) annotations: Vec<LineAnnotation<'a>>,
}
