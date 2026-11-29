use std::{io, path::PathBuf};

use crate::file::SpannedFile;

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileMapFileIdx(usize);

#[derive(Debug)]
pub struct FileMap {
    pub files: Vec<SpannedFile>, // TODO: change to an irreductible vec
}

impl FileMap {
    #[inline]
    pub const fn new() -> Self {
        Self { files: vec![] }
    }

    #[inline]
    pub fn load_file(&mut self, path: PathBuf) -> io::Result<FileMapFileIdx> {
        let file = SpannedFile::from_load(path)?;

        Ok(self.append_file(file))
    }

    #[inline]
    pub fn append_file(&mut self, file: SpannedFile) -> FileMapFileIdx {
        let idx = FileMapFileIdx(self.files.len());
        self.files.push(file);

        idx
    }

    #[inline]
    pub fn file(&self, idx: FileMapFileIdx) -> &SpannedFile {
        &self.files[idx.0]
    }

    #[inline]
    pub fn file_mut(&mut self, idx: FileMapFileIdx) -> &mut SpannedFile {
        &mut self.files[idx.0]
    }
}
