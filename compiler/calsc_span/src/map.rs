use std::{io, path::PathBuf};

use crate::file::SourceFile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct SourceMapFileIdx(usize);

#[derive(Debug)]
pub struct SourceMap {
    pub files: Vec<SourceFile>,
}

impl SourceMap {
    pub const fn new() -> SourceMap {
        Self { files: vec![] }
    }

    pub fn append_load(&mut self, path: PathBuf) -> io::Result<SourceMapFileIdx> {
        let file = SourceFile::from_file(path)?;

        Ok(self.append(file))
    }

    pub fn append_str(&mut self, str: String) -> SourceMapFileIdx {
        let file = SourceFile::from_str(str);

        self.append(file)
    }

    pub fn append(&mut self, file: SourceFile) -> SourceMapFileIdx {
        let idx = SourceMapFileIdx(self.files.len());
        self.files.push(file);

        idx
    }

    pub fn file(&self, idx: SourceMapFileIdx) -> &SourceFile {
        &self.files[idx.0]
    }

    pub fn file_mut(&mut self, idx: SourceMapFileIdx) -> &mut SourceFile {
        &mut self.files[idx.0]
    }
}
