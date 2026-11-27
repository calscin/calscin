use std::{
    fs, io,
    path::{Path, PathBuf},
    range::Range,
};

use crate::{BytePos, file::lines::FileLines};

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

        Ok(Self {
            name,
            contents,
            lines: FileLines::new(),
        })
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
}
