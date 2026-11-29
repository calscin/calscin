use std::{collections::VecDeque, ptr};

use calsc_span::{SpanContext, source::SourcedSpan};

use crate::{
    DiagnosticEmitContext, Level,
    diags::span::LabelledSpan,
    fmt::span::block::{MAX_LINE_LEN, SECONDARY_SPAN_UNDER},
};

pub struct BlockAnnotation {
    pub start_ind: usize,
    pub end_ind: usize,
    pub label: Option<String>,
    pub level: Option<Level>,
    pub underline: u8,
}

pub enum BoardEntry {
    Annotations(u64, [u8; MAX_LINE_LEN]),
    Code(u64, usize, [u8; MAX_LINE_LEN]),
}

/// Rendering board to handle advanced spans (like cross-line spans).
pub struct AnnotatedBoard {
    pub entries: VecDeque<BoardEntry>,
}

impl AnnotatedBoard {
    /// Spans should be sorted by length!
    pub fn new(lines: &[&str], spans: &[BlockAnnotation]) -> Self {
        let mut entries = VecDeque::new();

        for line_idx in 0..lines.len() {
            entries.push_back(BoardEntry::code(lines[line_idx], line_idx))
        }

        let mut board = Self { entries };

        // Add indicators
        for span in spans {
            let line_start = span.start_ind / MAX_LINE_LEN;
            let line_end = span.end_ind / MAX_LINE_LEN;

            // Handle lines that are full of the annotation
            if line_start != line_end {
                for line_idx in line_start + 1..line_end - 1 {
                    board.add_below_code_line(
                        line_idx,
                        BoardEntry::Annotations(1, [span.underline; MAX_LINE_LEN]),
                    );
                }

                // Handle the end line
                let mut end_annotated_line: [u8; MAX_LINE_LEN] = [b' '; MAX_LINE_LEN];
                end_annotated_line[0..line_end % MAX_LINE_LEN].fill(span.underline);

                // Handles the start line
                let mut start_annotated_line: [u8; MAX_LINE_LEN] = [b' '; MAX_LINE_LEN];
                start_annotated_line[line_start % MAX_LINE_LEN..].fill(span.underline);
            } else {
                let mut line: [u8; MAX_LINE_LEN] = [b' '; MAX_LINE_LEN];
                line[line_start % MAX_LINE_LEN..line_end % MAX_LINE_LEN].fill(span.underline);
            }

            // Handle the "start line"
            // This also is
        }

        board
    }

    pub fn add_below_code_line(&mut self, line_idx_to_find: usize, entry: BoardEntry) {
        let mut found_code_line = false;

        let mut iter = self.entries.iter();
        let mut ind = 0;

        loop {
            let next = iter.next();

            if let Some(next) = next {
                if let BoardEntry::Code(_, line_idx, _) = next {
                    if found_code_line {
                        break;
                    }

                    if *line_idx == line_idx_to_find {
                        found_code_line = true;
                    }
                }
            } else {
                break;
            }

            ind += 1;
        }

        self.entries.insert(ind, entry);
    }
}

impl BoardEntry {
    pub fn code(line: &str, line_idx: usize) -> Self {
        let mut arr = [b' '; MAX_LINE_LEN];
        arr.copy_from_slice(line.as_bytes());

        Self::Code(Self::build_presence_mask(line.as_bytes()), line_idx, arr)
    }

    pub fn annotation() -> Self {
        Self::Annotations(0, [b' '; MAX_LINE_LEN])
    }

    pub fn annotation_prefilled(line: &[u8; MAX_LINE_LEN]) -> Self {
        Self::Annotations(Self::build_presence_mask(line), line.clone())
    }

    pub fn is_code(&self) -> bool {
        matches!(self, Self::Code(_, _, _))
    }

    pub fn inner_str(&self) -> &str {
        unsafe {
            match self {
                Self::Code(_, _, line) => str::from_utf8_unchecked(line),
                Self::Annotations(_, line) => str::from_utf8_unchecked(line),
            }
        }
    }

    fn build_presence_mask(line: &[u8]) -> u64 {
        let mut mask = 1;

        for i in 0..line.len() {
            if line[i] == b' ' {
                mask &= !(1 << i);
            }
        }

        mask
    }
}

impl BlockAnnotation {
    pub fn from_labelled(
        span: LabelledSpan,
        level: Level,
        ctx: &DiagnosticEmitContext,
    ) -> BlockAnnotation {
        let span_ctx: &SpanContext = unsafe { ctx.spans.as_ref() };
        let file = span_ctx.file_map.file(span.span.source.file_idx);

        let (_, start_col) = file.lines.search(span.span.span.start()).unwrap_or((0, 0));
        let (_, end_col) = file
            .lines
            .search(span.span.span.end())
            .unwrap_or((0, span.label.len() as u32));

        BlockAnnotation {
            start_ind: start_col as usize,
            end_ind: end_col as usize,
            label: None,
            level: Some(level),
            underline: SECONDARY_SPAN_UNDER,
        }
    }

    #[inline]
    pub fn from_labelless(
        span: SourcedSpan,
        level: Level,
        ctx: &DiagnosticEmitContext,
        underline: u8,
    ) -> BlockAnnotation {
        let span_ctx: &SpanContext = unsafe { ctx.spans.as_ref() };
        let file = span_ctx.file_map.file(span.source.file_idx);

        let (_, start_col) = file.lines.search(span.span.start()).unwrap_or((0, 0));
        let (_, end_col) = file.lines.search(span.span.end()).unwrap_or((0, 0));

        BlockAnnotation {
            start_ind: start_col as usize,
            end_ind: end_col as usize,
            label: None,
            level: Some(level),
            underline,
        }
    }
}
