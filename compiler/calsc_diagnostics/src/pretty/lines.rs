use calsc_span::{FilePos, file::SourceFile};

use crate::pretty::{
    PrettyEmitter, overlaps,
    parts::{Annotation, AnnotationKind},
};

#[derive(Clone, Debug)]
pub(crate) enum LineAnnotationType {
    Singleline,
    MultiStart(usize),
    MultiEnd(usize),
    MultiL(usize),
}

#[derive(Clone, Debug)]
pub(crate) struct LineAnnotation<'a> {
    pub start: FilePos,
    pub end: FilePos,
    pub kind: AnnotationKind,
    pub label: Option<&'a str>,
    pub t: LineAnnotationType,
    pub highlight: bool,
}

#[derive(Clone)]
pub struct MultiLineAnnot<'a> {
    pub depth: usize,
    pub start: FilePos,
    pub end: FilePos,
    pub kind: AnnotationKind,
    pub label: Option<&'a str>,
    pub overlaps_exact: bool,
    pub highlight: bool,
}

impl<'a> LineAnnotation<'a> {
    pub fn is_primary(&self) -> bool {
        matches!(self.kind, AnnotationKind::Primary)
    }

    pub fn overlaps(&self, other: &LineAnnotation<'a>, padding: usize) -> bool {
        overlaps(
            self.start.display_col(),
            self.end.display_col() + padding,
            other.start.display_col(),
            other.end.display_col(),
            false,
        )
    }

    pub fn takes_space(&self) -> bool {
        matches!(
            self.t,
            LineAnnotationType::MultiStart(_) | LineAnnotationType::MultiEnd(_)
        )
    }

    pub fn is_line(&self) -> bool {
        matches!(self.t, LineAnnotationType::MultiL(_))
    }

    pub fn len(&self) -> usize {
        self.end.display_col().abs_diff(self.start.display_col())
    }
}

impl<'a> MultiLineAnnot<'a> {
    pub fn same_span(&self, other: &MultiLineAnnot<'a>) -> bool {
        self.start == other.start && self.end == other.end
    }

    pub fn make_start(&self) -> LineAnnotation<'a> {
        LineAnnotation {
            start: self.start.clone(),
            end: self.end.clone().add_column(1),
            kind: self.kind.clone(),
            label: None,
            t: LineAnnotationType::MultiStart(self.depth),
            highlight: self.highlight,
        }
    }

    pub fn make_end(&self) -> LineAnnotation<'a> {
        LineAnnotation {
            start: self.start.clone().sub_column(1),
            end: self.end.clone(),
            kind: self.kind.clone(),
            label: self.label.clone(),
            t: LineAnnotationType::MultiEnd(self.depth),
            highlight: self.highlight,
        }
    }

    pub fn make_line(&self) -> LineAnnotation<'a> {
        LineAnnotation {
            start: self.start.clone(),
            end: self.end.clone(),
            kind: self.kind.clone(),
            label: None,
            t: LineAnnotationType::MultiL(self.depth),
            highlight: self.highlight,
        }
    }
}

#[derive(Debug)]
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
        fold: bool,
    ) -> (usize, Vec<AnnotatedLineInfo<'a>>);

    fn preserve_line<'a>(&'a self, infos: &mut Vec<AnnotatedLineInfo<'a>>, line_idx: usize);
    fn append_annot<'a>(
        &'a self,
        infos: &mut Vec<AnnotatedLineInfo<'a>>,
        line_idx: usize,
        line: LineAnnotation<'a>,
    );
}

impl PrettiedEmitSourceMap for SourceFile {
    fn annot_lines<'a>(
        &'a self,
        annotations: Vec<Annotation<'a>>,
        emit: &PrettyEmitter<'a>,
        fold: bool,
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
            let mut end = self
                .lines
                .search(annotation.span.end)
                .expect("Couldn't parse line end info!");

            if annotation.kind == AnnotationKind::Visible {
                for line_idx in start.line_idx..=end.line_idx {
                    self.preserve_line(&mut line_infos, line_idx);
                }

                continue;
            }

            if start.line_idx == end.line_idx && start.byte_column == end.byte_column {
                end.byte_column = end.byte_column + 1;
            }

            if start.line_idx == end.line_idx {
                let line_ann = LineAnnotation {
                    start: start.clone(),
                    end,
                    kind: annotation.kind,
                    label: annotation.label,
                    t: LineAnnotationType::Singleline,
                    highlight: annotation.highlight,
                };
                self.append_annot(&mut line_infos, start.line_idx, line_ann);
            } else {
                multilines_anots.push(MultiLineAnnot {
                    depth: 1,
                    start,
                    end,
                    kind: annotation.kind,
                    label: annotation.label,
                    overlaps_exact: false,
                    highlight: annotation.highlight,
                });
            }
        }

        let mut primary_spans = vec![];

        multilines_anots.sort_by_key(|ml| (ml.start.line_idx, usize::MAX - ml.end.line_idx));
        for (outer_i, annota) in multilines_anots.clone().into_iter().enumerate() {
            if annota.kind.is_primary() {
                primary_spans.push((annota.start.clone(), annota.end.clone()));
            }

            for (inner_i, ann) in &mut multilines_anots.iter_mut().enumerate() {
                if !annota.same_span(ann)
                    && overlaps(
                        annota.start.line_idx,
                        annota.end.line_idx,
                        ann.start.line_idx,
                        ann.end.line_idx,
                        true,
                    )
                {
                    ann.depth += 1;
                } else if annota.same_span(ann) && outer_i != inner_i {
                    ann.overlaps_exact = true;
                } else {
                    if primary_spans
                        .iter()
                        .any(|(s, e)| ann.start == *s && ann.end == *e)
                    {
                        ann.kind = AnnotationKind::Primary;
                    }
                    break;
                }
            }
        }

        let mut max_depth = 0;
        for ann in &multilines_anots {
            max_depth = max_depth.max(ann.depth);
        }

        for a in &mut multilines_anots {
            a.depth = max_depth - a.depth + 1;
        }

        for ann in multilines_anots {
            let mut end_ann = ann.make_end();

            if ann.overlaps_exact {
                end_ann.t = LineAnnotationType::Singleline;
            } else {
                self.append_annot(&mut line_infos, ann.start.line_idx, ann.make_start());

                let middle = (ann.start.line_idx + 4).min(ann.end.line_idx);

                let filter = |s: &str| {
                    let s = s.trim();

                    !["", "{", "}", "(", ")", "[", "]"].contains(&s)
                };

                let until = (ann.start.line_idx..middle)
                    .rev()
                    .filter_map(|line| Some((line + 1, self.line_str(line))))
                    .find(|(_, s)| filter(s))
                    .map_or(ann.start.line_idx, |(line, _)| line);

                for line in ann.start.line_idx + 1..until {
                    self.append_annot(&mut line_infos, line, ann.make_line());
                }

                let line_end = ann.end.line_idx - 1;
                let end_is_empty = !filter(self.line_str(line_end));

                if middle < line_end && !end_is_empty {
                    self.append_annot(&mut line_infos, line_end, ann.make_line());
                }
            }
            self.append_annot(&mut line_infos, end_ann.end.line_idx, end_ann);
        }

        if fold {
            line_infos.retain(|l| !l.annotations.is_empty() || l.keep);
        }

        (max_depth, line_infos)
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

    fn append_annot<'a>(
        &'a self,
        infos: &mut Vec<AnnotatedLineInfo<'a>>,
        line_idx: usize,
        line: LineAnnotation<'a>,
    ) {
        if let Some(info) = infos.iter_mut().find(|i| i.line_index == line_idx) {
            info.annotations.push(line);
        } else {
            let (idx, _) = self
                .lines
                .lines()
                .iter()
                .enumerate()
                .find(|(idx, _)| idx == &line_idx)
                .unwrap();

            infos.push(AnnotatedLineInfo {
                line: self.line_str(idx),
                line_index: idx,
                annotations: vec![line],
                keep: false,
            })
        }
    }
}
