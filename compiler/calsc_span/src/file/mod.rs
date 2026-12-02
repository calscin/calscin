use std::{fs, io, path::PathBuf};

use crate::file::lines::FileLines;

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
}
