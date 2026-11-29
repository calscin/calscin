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
    fmt::{DiagnosticFormat, span::annotations::AnnotatedBoard},
};

pub struct CodeBlock {
    pub primary_span: SourcedSpan,
    pub board: AnnotatedBoard,
}

impl DiagnosticFormat for CodeBlock {
    fn diagnostic_fmt(
        &self,
        _ctx: &DiagnosticEmitContext,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        writeln!(
            f,
            "{:-width$}>",
            "",
            width = self.board.biggest_line_number + 1
        )?; // --> arrow

        // Line start
        for _ in 0..START_END_GAP {
            write_margin(None, self.board.biggest_line_number, f)?;
            f.write_char('\n')?;
        }

        for entry in &self.board.entries {
            let num = entry.line_num();
            write_margin(num, self.board.biggest_line_number, f)?;

            f.write_str(entry.inner_str())?;
            f.write_char('\n')?;
        }

        // Line end
        for _ in 0..START_END_GAP {
            write_margin(None, self.board.biggest_line_number, f)?;
            f.write_char('\n')?;
        }

        Ok(())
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
