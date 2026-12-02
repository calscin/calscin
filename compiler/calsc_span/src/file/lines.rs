use crate::BytePos;

pub const START_LINE: SpanLine = SpanLine::new(BytePos(0));

#[derive(Debug)]
pub struct SpanLine {
    pub start: BytePos,
}

#[derive(Debug)]
pub struct FileLines {
    pub(crate) lines: Vec<SpanLine>,
    is_completed: bool,
}

pub type FilePos = (usize, BytePos);

impl FileLines {
    #[inline]
    pub fn new() -> FileLines {
        Self {
            lines: vec![START_LINE],
            is_completed: false,
        }
    }

    #[inline]
    pub fn append_line(&mut self, line: SpanLine) {
        self.lines.push(line);
    }

    #[inline]
    pub fn search(&self, pos: BytePos) -> Option<FilePos> {
        if self.lines.is_empty() {
            return None;
        }

        let line_idx = self.lines.partition_point(|line| line.start <= pos) - 1;

        if line_idx == self.lines.len() - 1 && !self.is_completed {
            return None; // Require to have the next to line to truly know when it ends.
        }

        let line_col = self.lines[line_idx].start;

        Some((line_idx, line_col))
    }

    #[inline]
    pub fn line_sart(&self, line_idx: usize) -> BytePos {
        self.lines[line_idx].start
    }

    #[inline]
    pub fn line_end(&self, line_idx: usize) -> Option<BytePos> {
        if self.lines.len() <= line_idx + 1 {
            return None;
        }

        let end = self.lines[line_idx + 1].start - 1;

        Some(end)
    }

    #[inline]
    pub const fn is_complete(&self) -> bool {
        self.is_completed
    }

    #[inline]
    pub const fn complete(&mut self) {
        debug_assert!(
            !self.is_completed,
            "Attempted to complete already-completed FileLines"
        );

        self.is_completed = true;
    }
}

impl SpanLine {
    #[inline]
    pub const fn new(start: BytePos) -> SpanLine {
        Self { start }
    }
}
