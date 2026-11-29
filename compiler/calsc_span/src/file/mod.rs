use std::{
    fs, io,
    path::{Path, PathBuf},
    range::Range,
};

use crate::{
    BytePos,
    file::lines::{FileLines, SpannedLine},
};

pub mod lines;

#[derive(Debug)]
pub struct SpannedFile {
    pub name: PathBuf,

    pub contents: String,

    pub lines: FileLines,
}

pub struct RealFileLocation<'name> {
    pub name: &'name Path,
    pub line: BytePos,
    pub column: BytePos,
}

impl SpannedFile {
    #[inline]
    pub fn new(name: PathBuf, contents: String) -> SpannedFile {
        Self {
            name,
            contents,
            lines: FileLines::new(),
        }
    }

    #[inline]
    pub fn from_load(name: PathBuf) -> io::Result<SpannedFile> {
        let contents = fs::read_to_string(&name)?;

        let mut instance = Self::new(name, contents);
        instance.analyze_contents();

        Ok(instance)
    }

    fn analyze_contents(&mut self) {
        let mut i = 0;
        let src_bytes = self.contents.as_bytes();

        while i < src_bytes.len() {
            let byte = unsafe { *src_bytes.get_unchecked(i) };

            if byte == b'\n' {
                self.lines
                    .append_line(SpannedLine::new(BytePos(i as u32 + 1)));
            }

            i += 1;
        }
    }

    pub fn lined_str_range(&self, start: BytePos, end: BytePos) -> Option<Range<usize>> {
        let (start_line, _) = self.lines.search(start)?;
        let (end_line, _) = self.lines.search(end)?;

        let start_line_ind = self.lines.lines[start_line as usize].start;
        let end_line_end = self.lines.line_end(end_line);

        if let Some(end_line_end) = end_line_end {
            Some(Range {
                start: start_line_ind.0 as usize,
                end: end_line_end.0 as usize,
            })
        } else {
            Some(Range {
                start: start_line_ind.0 as usize,
                end: self.contents.len(),
            })
        }
    }

    pub fn line_size(&self, line_idx: usize) -> BytePos {
        self.lines
            .line_end(line_idx as u32)
            .unwrap_or(BytePos(self.contents.len() as u32))
            - self.lines.lines[line_idx].start
    }

    pub fn line_str(&self, line_idx: usize) -> &str {
        //println!("{:?}", self.lines);

        &self.contents[self.lines.lines[line_idx].start.0 as usize
            ..self
                .lines
                .line_end(line_idx as u32)
                .unwrap_or(BytePos(self.contents.len() as u32))
                .0 as usize]
    }
}
