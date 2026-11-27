use std::range::Range;

use crate::BytePos;

pub const START_LINE: SpannedLine = SpannedLine::new(BytePos(0));

#[derive(Debug)]
pub struct SpannedLine {
    pub start: BytePos,
}

#[derive(Debug)]
pub struct FileLines {
    pub(crate) lines: Vec<SpannedLine>,
}

impl FileLines {
    pub fn new() -> FileLines {
        Self {
            lines: vec![START_LINE],
        }
    }

    pub fn append_line(&mut self, line: SpannedLine) {
        self.lines.push(line);
    }

    #[inline]
    pub fn search(&self, pos: BytePos) -> Option<(u32, u32)> {
        if self.lines.is_empty() {
            return None;
        }

        println!(
            "Lines start: {:?}",
            self.lines.iter().map(|f| f.start).collect::<Vec<_>>()
        );

        let line_idx = self.lines.partition_point(|line| line.start <= pos) - 1;

        let line_col = pos - self.lines[line_idx].start;

        Some((line_idx as u32, line_col.0))
    }

    pub fn line_end(&self, line_idx: u32) -> Option<BytePos> {
        let line_idx_idx = line_idx as usize;

        if self.lines.len() <= line_idx_idx + 1 {
            return None;
        }

        let end = self.lines[line_idx_idx + 1].start - 2;

        Some(end)
    }
}

impl SpannedLine {
    pub const fn new(start: BytePos) -> SpannedLine {
        Self { start }
    }
}
