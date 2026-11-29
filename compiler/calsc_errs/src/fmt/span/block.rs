use std::{
    collections::HashMap,
    fmt::{self, Display, Write},
};

use calsc_span::{SpanContext, source::SourcedSpan};
use calsc_utils::str::split_at_len;

pub const START_END_GAP: usize = 1;
pub const LINE_NUMBER_GAP: char = ' ';
pub const LINE_CONTENTS_MARGIN_GAP: &'static str = " ";

pub const PRIMARY_SPAN_INDICATOR: &'static str = "-->";

pub const PRIMARY_SPAN_UNDER: u8 = b'^';
pub const SECONDARY_SPAN_UNDER: u8 = b'#';

pub const MARGIN_SEPERATOR: char = '|';

pub const MAX_LINE_LEN: usize = 50;

pub const ANNOTATION_PLACE_LABEL_GAP: usize = 1;
pub const ANNOTATION_NEWLINE: u8 = b'|';

use crate::{
    DiagnosticEmitContext,
    fmt::{
        DiagnosticFormat,
        span::annotations::{AnnotatedBoard, BlockAnnotation},
    },
};

pub struct CodeBlock {
    pub primary_span: SourcedSpan,
    pub lines: HashMap<u32, BlockLine>,
    pub labels: BlockAnnotatedLabel,
}

pub struct BlockLine {
    pub line_idx: u32,
    pub annotations: Vec<BlockAnnotation>,
}

pub struct BlockAnnotatedLabel {
    pub label: String,

    /// line, col
    pub usages: Vec<(usize, usize)>,
}

impl DiagnosticFormat for CodeBlock {
    fn diagnostic_fmt(
        &self,
        ctx: &DiagnosticEmitContext,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let mut biggest_line_number: usize = 0;

        for line in &self.lines {
            biggest_line_number = biggest_line_number.max((line.0 + 1).ilog10() as usize);
        }

        write!(f, "{:-width$}>", "", width = biggest_line_number + 1)?; // --> arrow

        // Line start
        for _ in 0..START_END_GAP {
            write_margin(None, biggest_line_number, f)?;
        }

        for (_, line) in &self.lines {
            line.fmt_for_diag(ctx, f, biggest_line_number, self)?;
        }

        // Line end
        for _ in 0..START_END_GAP {
            write_margin(None, biggest_line_number, f)?;
        }

        Ok(())
    }
}

impl BlockLine {
    pub fn fmt_for_diag(
        &self,
        ctx: &DiagnosticEmitContext,
        f: &mut std::fmt::Formatter<'_>,
        biggest_line_number_size: usize,
        block: &CodeBlock,
    ) -> std::fmt::Result {
        let line_contents = split_at_len(
            self.get_line(ctx, block)
                .unwrap_or("couldn't read this line! out of bounds"),
            MAX_LINE_LEN,
        );

        let mut board = AnnotatedBoard::new(&line_contents, &self.annotations);

        for entry in &board.entries {
            let num = if entry.is_code() {
                Some(self.line_idx)
            } else {
                None
            };
            write_margin(num, biggest_line_number_size, f)?;

            f.write_str(entry.inner_str())?;
            f.write_char('\n')?;
        }

        Ok(())
    }

    fn get_line(&self, ctx: &DiagnosticEmitContext, block: &CodeBlock) -> Option<&str> {
        let span_ctx: &SpanContext = unsafe { ctx.spans.as_ref() };
        let file = span_ctx.file_map.file(block.primary_span.source.file_idx);

        let line_start = file.lines.line_start(self.line_idx)?;
        let range = file.lined_str_range(line_start, line_start)?;

        Some(&file.contents[range])
    }
}

impl CodeBlock {
    #[inline]
    pub fn new(primary_span: SourcedSpan) -> Self {
        Self {
            primary_span,
            lines: HashMap::new(),
        }
    }

    pub fn annotate_line(&mut self, line_idx: u32, annotation: BlockAnnotation) {
        if let Some(line) = self.lines.get_mut(&line_idx) {
            line.annotations.push(annotation)
        } else {
            let line = BlockLine {
                line_idx,
                annotations: vec![annotation],
            };

            self.lines.insert(line_idx, line);
        }
    }
}

fn write_margin(
    line_idx: Option<u32>,
    biggest_line_number_size: usize,
    f: &mut std::fmt::Formatter<'_>,
) -> fmt::Result {
    // <idx> |

    if let Some(line_idx) = line_idx {
        write!(
            f,
            "{:^width$}",
            line_idx + 1,
            width = biggest_line_number_size,
        )?; // <idx>
    } else {
        write!(f, "{:width$}", "", width = biggest_line_number_size)?;
    }

    f.write_char(LINE_NUMBER_GAP)?; // " "
    f.write_char(MARGIN_SEPERATOR)?; // |

    // <gap>line
    f.write_str(LINE_CONTENTS_MARGIN_GAP)
}
