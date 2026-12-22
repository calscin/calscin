//!
//! Line utilities within the pretty emitter (`crate::pretty`).
//!

use calsc_span::{FilePos, file::SourceFile};

use crate::pretty::{
    PrettyEmitter, overlaps,
    parts::{Annotation, AnnotationKind},
};

/// Defines the type of annotation a line can posses.
/// This annotation type usually is linked to strictly rendering purposes
/// and do not usually reflect the the *category* of annotation.
#[derive(Clone, Debug)]
pub(crate) enum LineAnnotationType {
    /// An annotation that fits within a single line of spans.
    Singleline,

    /// An annotation that fits into multiple lines of spans.
    ///
    /// This type indicates that this is the first line of such lines
    /// for the given annotation.
    ///
    /// Field represents the depth.
    ///
    MultiStart(usize),

    /// An annotation that fits into multiple lines of spans.
    ///
    /// This type indicates that this is the last line of such lines
    /// for the given annotation.
    ///
    /// Field represents the depth.
    ///
    MultiEnd(usize),

    /// An annotation that fits into multiple lines of spans.
    ///
    /// This type indicates that is a line contained within this
    /// series of lines for the given annotation (not the starting or ending line).
    ///
    /// Field represents the depth.
    ///
    #[allow(dead_code)]
    MultiL(usize),
}

/// Represents an annotation associated to a line.
#[derive(Clone, Debug)]
pub(crate) struct LineAnnotation<'a> {
    /// The starting real file position.
    pub start: FilePos,

    /// The ending real file position.
    pub end: FilePos,

    /// The *importance* type of the annotation.
    pub kind: AnnotationKind,

    /// The optional label of said annotation.
    pub label: Option<&'a str>,

    /// The rendering type of the annotation.
    pub t: LineAnnotationType,

    /// Determines if rendering this annotation should trigger a
    /// highlighting of the concerned region.
    pub highlight: bool,
}

/// Represents an annotation that is displayed within multiple file lines of span.
#[derive(Clone)]
pub struct MultiLineAnnot<'a> {
    /// The depth of the annotation.
    pub depth: usize,

    /// The starting real file position.
    pub start: FilePos,

    /// The ending real file position.
    pub end: FilePos,

    /// The *importance* kind of the annotation.
    pub kind: AnnotationKind,

    /// The optional label associated to the annotation.
    pub label: Option<&'a str>,

    /// Does this annotation exactly overlaps another.
    /// This is mostly used as a rendering state and shouldn't be
    /// set by default unless required.
    pub overlaps_exact: bool,

    /// Determines if rendering this annotation should trigger a
    /// highlighting of the concerned region.
    pub highlight: bool,
}

impl<'a> LineAnnotation<'a> {
    /// Determines if the annotation is a primary annotation.
    /// This checks the *importance type* of the annotation for [`AnnotationKind::Primary`].
    pub fn is_primary(&self) -> bool {
        matches!(self.kind, AnnotationKind::Primary)
    }

    /// Checks if this annotation's position overlaps with another annotation `other` (exlusive)
    /// with a potential `padding` applied to the end of `self`'s position within the calculations.
    pub fn overlaps(&self, other: &LineAnnotation<'a>, padding: usize) -> bool {
        overlaps(
            self.start.display_col(),
            self.end.display_col() + padding,
            other.start.display_col(),
            other.end.display_col(),
            false,
        )
    }

    /// Determines if this annotation takes *significant space*.
    /// This is heavily for rendering purposes and merely checks if
    /// `self` is either [`LineAnnotationType::MultiStart`] or [`LineAnnotationType::MultiEnd`].
    pub fn takes_space(&self) -> bool {
        matches!(
            self.t,
            LineAnnotationType::MultiStart(_) | LineAnnotationType::MultiEnd(_)
        )
    }

    /// Checks if the annotation is a multiline *line* ([`LineAnnotationType::MultiL`]).
    pub fn is_line(&self) -> bool {
        matches!(self.t, LineAnnotationType::MultiL(_))
    }

    /// Determines the length (*in columns*) between the start and end positions
    /// of this annotation.
    pub fn len(&self) -> usize {
        self.end.display_col().abs_diff(self.start.display_col())
    }
}

impl<'a> MultiLineAnnot<'a> {
    /// Determines if this annotation has the same position as the provied `other` annotation.
    pub fn same_span(&self, other: &MultiLineAnnot<'a>) -> bool {
        self.start == other.start && self.end == other.end
    }

    /// Makes a [`LineAnnotation`] corresponding to the starting
    /// line of the multi line annotation.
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

    /// Makes a [`LineAnnotation`] corresponding to the ending
    /// line of the multi line annotation.
    pub fn make_end(&self) -> LineAnnotation<'a> {
        LineAnnotation {
            start: self.start.clone().sub_column(1),
            end: self.end.clone(),
            kind: self.kind.clone(),
            label: self.label,
            t: LineAnnotationType::MultiEnd(self.depth),
            highlight: self.highlight,
        }
    }

    /// Makes a [`LineAnnotation`] corresponding to a normal line
    /// of the multi line annotation.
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

/// Computed information about a source line.
/// It holds information such as the source contents for said line,
/// it's real index, if it should be explicitly preserved and it's associated annotations.
#[derive(Debug)]
pub(crate) struct AnnotatedLineInfo<'a> {
    /// The source contents for the line.
    pub(crate) line: &'a str,

    /// The next line after this one if there is one.
    /// This only exists because the rendering needs it at some point
    pub(crate) next_line: Option<&'a str>,

    /// The real index of the line (first line of source is index `0`).
    pub(crate) line_index: usize,

    /// The associated annotations with the source line.
    pub(crate) annotations: Vec<LineAnnotation<'a>>,

    /// Determines if the line should be preserved upon folding even if
    /// no annotations are associated to it.
    pub(crate) keep: bool,
}

/// A source map that can be used within the pretty emitter.
///
/// This has an implementation on [`SourceMap`](calsc_span::SourceMap) and only exists to allow this module
/// to append methods to [`SourceMap`](calsc_span::SourceMap).
///
pub trait PrettiedEmitSourceMap {
    /// Compute per-line annotation information as [`AnnotatedLineInfo`] from the given annotations.
    /// This uses the [`SourceMap`](calsc_span::SourceMap) contained information to generate them, allowing later rendering stages
    /// to essentially not need the Source Map as much.
    fn annot_lines<'a>(
        &'a self,
        annotations: Vec<Annotation<'a>>,
        emit: &PrettyEmitter<'a>,
        fold: bool,
    ) -> (usize, Vec<AnnotatedLineInfo<'a>>);

    /// Marks any [`AnnotatedLineInfo`] given with the line indice `line_idx` as *preserved*, meaning
    /// they will be rendered even if they do not hold any annotations.
    fn preserve_line<'a>(&'a self, infos: &mut Vec<AnnotatedLineInfo<'a>>, line_idx: usize);

    /// Appends a the given [`Annotation`] `line` to the annotation lines with the line indice `line_idx`.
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
        _emit: &PrettyEmitter<'a>,
        fold: bool,
    ) -> (usize, Vec<AnnotatedLineInfo<'a>>) {
        let content_len = self.contents.len();

        if let Some(annotation) = annotations
            .iter()
            .find(|a| content_len + 1 < a.span.end.inner() as usize)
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
                next_line: if i < self.lines.lines().len() {
                    Some(self.line_str(i))
                } else {
                    None
                },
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
                end.byte_column += 1;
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
                    .map(|line| (line + 1, self.line_str(line)))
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

            let next_line = if idx < self.lines.lines().len() {
                Some(self.line_str(idx + 1))
            } else {
                None
            };

            infos.push(AnnotatedLineInfo {
                line: self.line_str(idx),
                next_line,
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

            let next_line = if idx < self.lines.lines().len() {
                Some(self.line_str(idx + 1))
            } else {
                None
            };

            infos.push(AnnotatedLineInfo {
                line: self.line_str(idx),
                next_line,
                line_index: idx,
                annotations: vec![line],
                keep: false,
            })
        }
    }
}
