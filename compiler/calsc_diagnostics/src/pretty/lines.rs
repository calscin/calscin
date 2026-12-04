use calsc_span::{FilePos, SourceMap, file::SourceFile};

use crate::pretty::{
    PrettyEmitter,
    parts::{Annotation, AnnotationKind},
};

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
    pub(crate) keep: bool,
}

pub trait PrettiedEmitSourceMap {
    fn annot_lines<'a>(
        &'a self,
        annotations: Vec<Annotation<'a>>,
        emit: &PrettyEmitter<'a>,
    ) -> (usize, Vec<AnnotatedLineInfo<'a>>);

    fn preserve_line<'a>(&'a self, infos: &mut Vec<AnnotatedLineInfo<'a>>, line_idx: usize);
}

impl PrettiedEmitSourceMap for SourceFile {
    fn annot_lines<'a>(
        &'a self,
        annotations: Vec<Annotation<'a>>,
        emit: &PrettyEmitter<'a>,
    ) -> (usize, Vec<AnnotatedLineInfo<'a>>) {
        let content_len = self.contents.len();

        if let Some(annotation) = annotations
            .iter()
            .filter(|a| content_len + 1 < a.span.end.inner() as usize)
            .next()
        {
            panic!("Annotation {annotation:?} was out of scope!");
        }

        let mut line_infos = self
            .lines
            .lines()
            .iter()
            .enumerate()
            .map(|(i, _)| AnnotatedLineInfo {
                line: self.line_str(i),
                line_index: i,
                annotations: vec![],
                keep: false,
            })
            .collect::<Vec<_>>();

        let mut multilines_anots = vec![];

        for annotation in annotations {
            let start = self
                .lines
                .search(annotation.span.start)
                .expect("Couldn't parse line start info!");
            let end = self
                .lines
                .search(annotation.span.end)
                .expect("Couldn't parse line end info!");

            if annotation.kind == AnnotationKind::Visible {
                for line_idx in start.0..=end.0 {
                    self.preserve_line(&mut line_infos, line_idx);
                }

                continue;
            }
        }

        todo!()
    }

    fn preserve_line<'a>(&'a self, infos: &mut Vec<AnnotatedLineInfo<'a>>, line_idx: usize) {
        if let Some(info) = infos.iter_mut().find(|i| i.line_index == line_idx) {
            info.keep = true;
        } else {
            let (idx, _) = self
                .lines
                .lines()
                .iter()
                .enumerate()
                .find(|(i, _)| i == &line_idx)
                .unwrap();

            infos.push(AnnotatedLineInfo {
                line: self.line_str(idx),
                line_index: idx,
                annotations: vec![],
                keep: true,
            })
        }
    }
}
