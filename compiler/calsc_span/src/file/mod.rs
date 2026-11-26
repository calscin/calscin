use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::BytePos;

#[derive(Debug)]
pub struct SpannedFile {
    pub name: PathBuf,

    pub contents: String,

    pub lines: Vec<SpannedLine>,
}

#[derive(Debug)]
pub struct SpannedLine {
    pub start_ind: BytePos,
    pub len: u32,
}

pub struct RealFileLocation<'name> {
    pub name: &'name Path,
    pub line: BytePos,
    pub column: BytePos,
}

impl SpannedFile {
    #[inline]
    pub const fn new(name: PathBuf, contents: String) -> SpannedFile {
        Self {
            name,
            contents,
            lines: vec![],
        }
    }

    #[inline]
    pub fn from_load(name: PathBuf) -> io::Result<SpannedFile> {
        let contents = fs::read_to_string(&name)?;

        Ok(Self {
            name,
            contents,
            lines: vec![],
        })
    }

    #[inline]
    pub fn search_line(&self, pos: BytePos) -> Option<u32> {
        if self.lines.is_empty() {
            return None;
        }

        let line_idx = self.lines.partition_point(|line| line.start_ind <= pos);
        let line = &self.lines[line_idx];

        let line_end = line.start_ind + line.len;

        if pos >= line_end {
            return None; // Line overflow reached
        }

        Some(line_idx as u32)
    }

    #[inline]
    pub fn search_line_with_overflow(&mut self, pos: BytePos) -> u32 {
        let search = self.search_line(pos);

        if let Some(result) = search {
            result
        } else {
            self.load_next_line();

            let new_res = self
                .search_line(pos)
                .expect("load_next_line should've handled overflowed line! Is the Lexer too slow?");

            new_res
        }
    }

    pub fn get_line_col(&self, pos: BytePos) -> Option<(u32, u32)> {
        let line_idx = self.search_line(pos)?;
        let line = &self.lines[line_idx as usize];

        let column = (pos - line.start_ind).0;

        Some((line_idx, column))
    }

    pub fn get_line_col_with_overflow(&mut self, pos: BytePos) -> (u32, u32) {
        let line_idx = self.search_line_with_overflow(pos);
        let line = &self.lines[line_idx as usize];

        let column = (pos - line.start_ind).0;

        (line_idx, column)
    }

    #[inline]
    pub fn load_next_line(&mut self) {
        let furthest_valid_byte_pos = self
            .lines
            .last()
            .and_then(|line| Some(line.start_ind + line.len))
            .unwrap_or(BytePos(0));

        let mut idx: usize = furthest_valid_byte_pos.0 as usize;

        let sub_str = &self.contents[idx..];
        let mut sub_str_iter = sub_str.char_indices();

        loop {
            let next = sub_str_iter.next();

            if let Some((char_ind, char)) = next {
                idx = char_ind;

                if matches!(char, '\n' | '\0') {
                    break;
                }
            } else {
                break;
            }
        }

        let len = idx - furthest_valid_byte_pos.0 as usize;

        let new_line = SpannedLine::new(furthest_valid_byte_pos, len as u32);

        self.lines.push(new_line);
    }
}

impl SpannedLine {
    pub const fn new(start_ind: BytePos, len: u32) -> Self {
        SpannedLine { start_ind, len }
    }
}
