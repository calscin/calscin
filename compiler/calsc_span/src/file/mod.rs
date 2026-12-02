use std::{fs, io, path::PathBuf};

use crate::{
    BytePos,
    file::lines::{FileLines, SpanLine},
};

pub mod lines;

#[derive(Debug)]
pub struct SourceFile {
    pub name: Option<PathBuf>,
    pub contents: String,

    pub lines: FileLines,
}

impl SourceFile {
    pub fn from_str(contents: String) -> SourceFile {
        Self {
            name: None,
            contents,
            lines: FileLines::new(),
        }
    }

    pub fn from_file(path: PathBuf) -> io::Result<SourceFile> {
        let contents = fs::read_to_string(&path)?;

        Ok(Self {
            name: Some(path),
            contents,
            lines: FileLines::new(),
        })
    }

    pub fn complete_lines(&mut self) {
        debug_assert!(!self.lines.is_complete());

        let starting_point = self
            .lines
            .lines
            .last()
            .and_then(|line| Some(line.start))
            .unwrap_or(BytePos(0));

        let mut i: usize = starting_point.0 as usize;
        let source_bytes = self.contents.as_bytes();

        while i < source_bytes.len() {
            let byte = unsafe { *source_bytes.get_unchecked(i) };

            if byte == b'\n' {
                self.lines.append_line(SpanLine::new(BytePos(i as u32 + 1)));
            }

            i += 1;
        }

        self.lines.complete();
    }
}
