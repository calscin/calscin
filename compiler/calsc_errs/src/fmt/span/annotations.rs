use std::collections::VecDeque;

use calsc_span::{BytePos, SpanContext, source::SourcedSpan};

use crate::{
    DiagnosticEmitContext, Level,
    diags::span::LabelledSpan,
    fmt::span::block::{MAX_LINE_LEN, SECONDARY_SPAN_UNDER},
};

#[derive(Debug)]
pub struct BlockAnnotation {
    pub start_ind: usize,
    pub end_ind: usize,
    pub line: usize,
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
    pub biggest_line_number: usize,
}

impl AnnotatedBoard {
    /// Spans should be sorted by length!
    pub fn new(lines: &[(&str, usize)], spans: &[BlockAnnotation]) -> Self {
        let mut entries = VecDeque::new();
        let mut biggest_line_count = 0;

        for line_idx in 0..lines.len() {
            let line_number_size = lines[line_idx].1;
            let line_number_size = if line_number_size == 0 {
                1
            } else {
                (line_number_size + 10 - line_number_size).ilog10()
            };

            biggest_line_count = biggest_line_count.max(line_number_size as usize);

            entries.push_back(BoardEntry::code(lines[line_idx].0, lines[line_idx].1))
        }

        let mut board = Self {
            entries,
            biggest_line_number: biggest_line_count,
        };

        // Add indicators
        for span in spans {
            println!("- {span:?}");

            if let Some(entry) = board.indicator_line(span.line) {
                let size = (span.end_ind - span.start_ind) % MAX_LINE_LEN;
                entry.fill(span.start_ind % MAX_LINE_LEN, size, span.underline);
            } else {
                let mut line: [u8; MAX_LINE_LEN] = [b' '; MAX_LINE_LEN];
                line[span.start_ind % MAX_LINE_LEN..span.end_ind % MAX_LINE_LEN]
                    .fill(span.underline);

                board.add_below_code_line(span.line, BoardEntry::annotation_prefilled(&line));
            }
        }

        board
    }

    pub fn indicator_line(&mut self, line_idx_to_find: usize) -> Option<&mut BoardEntry> {
        let mut found_code_line = false;
        let mut iter = self.entries.iter_mut();

        loop {
            let next = iter.next();

            if let Some(next) = next {
                if let BoardEntry::Code(_, line_idx, _) = next {
                    if found_code_line && *line_idx != line_idx_to_find {
                        break;
                    };

                    if *line_idx == line_idx_to_find {
                        found_code_line = true;
                    }
                } else {
                    if found_code_line {
                        return Some(next);
                    }
                }
            } else {
                return None;
            }
        }

        return None;
    }

    pub fn add_below_code_line(
        &mut self,
        line_idx_to_find: usize,
        entry: BoardEntry,
    ) -> &mut BoardEntry {
        let mut found_code_line = false;

        let mut iter = self.entries.iter();
        let mut ind = 0;

        loop {
            let next = iter.next();

            if let Some(next) = next {
                if let BoardEntry::Code(_, line_idx, _) = next {
                    if found_code_line && *line_idx != line_idx_to_find {
                        break;
                    };

                    if *line_idx == line_idx_to_find {
                        found_code_line = true;
                    }
                }
            } else {
                break;
            }

            ind += 1;
        }

        self.entries.insert_mut(ind, entry)
    }
}

impl BoardEntry {
    pub fn code(line: &str, line_idx: usize) -> Self {
        let mut arr = [b' '; MAX_LINE_LEN];
        arr[0..line.len()].copy_from_slice(line.as_bytes());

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

    pub fn line_num(&self) -> Option<u32> {
        match self {
            Self::Annotations(_, _) => None,
            Self::Code(_, line, _) => Some(*line as u32),
        }
    }

    pub fn inner_str(&self) -> &str {
        unsafe {
            match self {
                Self::Code(_, _, line) => str::from_utf8_unchecked(line),
                Self::Annotations(_, line) => str::from_utf8_unchecked(line),
            }
        }
    }

    pub fn write(&mut self, offset: usize, source: &[u8], overr: bool) {
        match self {
            Self::Annotations(presence, contents) => {
                let mask = contents[offset..source.len() + offset].copy_from_slice(source);
                *presence |= ((1 << source.len()) - 1) << offset;
            }

            Self::Code(presence, _, contents) => {
                contents[offset..source.len() + offset].copy_from_slice(source);
                *presence |= ((1 << source.len()) - 1) << offset;
            }
        }
    }

    pub fn fill(&mut self, offset: usize, len: usize, b: u8) {
        match self {
            Self::Annotations(presence, contents) => {
                contents[offset..len + offset].fill(b);
                *presence |= ((1 << len) - 1) << offset;
            }

            Self::Code(presence, _, contents) => {
                contents[offset..len + offset].fill(b);
                *presence |= ((1 << len) - 1) << offset;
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
    pub fn make_multiline_annotation(
        span: SourcedSpan,
        level: Option<Level>,
        label: Option<String>,
        underline: u8,
        ctx: &DiagnosticEmitContext,
    ) -> Vec<BlockAnnotation> {
        let span_ctx: &SpanContext = unsafe { ctx.spans.as_ref() };
        let file = span_ctx.file_map.file(span.source.file_idx);

        let (start_line, start_col) = file.lines.search(span.span.start()).unwrap_or((0, 0));

        let (end_line, end_col) = file.lines.search(span.span.end()).unwrap_or((0, 0));

        let mut annotations: Vec<BlockAnnotation> =
            Vec::with_capacity((end_line - start_line + 1) as usize);

        if start_line != end_line {
            // Start
            annotations.push(BlockAnnotation {
                start_ind: start_col as usize,
                line: start_line as usize,
                end_ind: file.line_size(start_line as usize).0 as usize,
                label: label.clone(),
                level: level.clone(),
                underline,
            });

            // During
            for line_idx in start_line + 1..end_line {
                annotations.push(BlockAnnotation {
                    start_ind: 0,
                    line: line_idx as usize,
                    end_ind: file.line_size(line_idx as usize).0 as usize,
                    label: label.clone(),
                    level: level.clone(),
                    underline,
                })
            }

            annotations.push(BlockAnnotation {
                start_ind: 0,
                line: end_line as usize,
                end_ind: end_col as usize,
                label: label.clone(),
                level: level.clone(),
                underline,
            })
        } else {
            annotations.push(BlockAnnotation {
                start_ind: start_col as usize,
                line: start_line as usize,
                end_ind: end_col as usize,
                label,
                level,
                underline,
            })
        }

        annotations
    }
}
