//!
//! The container / map for all known [`SourceFile`].
//! Underneath, this stores files and gives a custom indice type
//! ([`SourceMapFileIdx`]) to guarantee no overflows.
//!

use std::{io, path::PathBuf};

use crate::file::SourceFile;

/// Represents a indice of a [`SourceFile`] within a [`SourceMap`].
/// This is equivalent and ABI compatible with a [`u32`] altough
/// instancing one yourself isn't recommended.
/// Get one using [`SourceMap`] methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct SourceMapFileIdx(u32);

/// The source map.
/// Container of all [`SourceFile`] and allows their storage within the
/// global spanning context.
#[derive(Debug)]
pub struct SourceMap {
    /// The stored collection of source files.
    pub files: Vec<SourceFile>,
}

impl SourceMap {
    /// Creates an empty [`SourceMap`].
    ///
    /// # Example
    /// ```
    /// use calsc_span::map::SourceMap;
    ///
    /// let map: SourceMap = SourceMap::new();
    /// ```
    ///
    pub const fn new() -> SourceMap {
        Self { files: vec![] }
    }

    /// Loads a file using the given file path `path` and appends it
    /// within the source map. This loads the file using
    /// [`io::read_to_string`].
    ///
    /// # Returns
    /// This returns an [`io::Result`] because the function can fail (and will always fail because of *IO* when it does).
    ///
    /// # Example
    /// ```dont_run
    /// use calsc_span::map::{SourceMap, SourceMapFileIdx};
    ///
    /// let mut map: SourceMap = SourceMap::new();
    /// let idx: SourceMapFileIdx = map.append_load("helloworld.txt".into())
    ///     .expect("Couldn't load file helloworld.txt!");
    /// ```
    ///
    pub fn append_load(&mut self, path: PathBuf) -> io::Result<SourceMapFileIdx> {
        if self.files.len() >= u32::MAX as usize {
            return Err(io::ErrorKind::QuotaExceeded.into());
        }

        // SAFETY: Safe because upper "if" checks for self.files.len to be fitting in u32
        let f_idx = SourceMapFileIdx(self.files.len() as u32);

        let file = SourceFile::from_file(path, f_idx)?;
        self.files.push(file);

        Ok(f_idx)
    }

    /// Creates an unamed "file" with the given `str` contents.
    /// This generally cannot fail, unlike [`Self::append_load`] which can
    /// because of IO.
    ///
    /// # Example
    /// ```
    /// use calsc_span::map::{SourceMap, SourceMapFileIdx};
    ///
    /// let mut map: SourceMap = SourceMap::new();
    /// let idx: SourceMapFileIdx = map.append_str("meow :3".to_string())
    ///      .expect("Map too big!");
    /// ```
    ///
    pub fn append_str(&mut self, str: String) -> Result<SourceMapFileIdx, ()> {
        if self.files.len() >= u32::MAX as usize {
            return Err(());
        }

        // SAFETY: Safe because upper "if" checks for self.files.len to be fitting in u32
        let f_idx = SourceMapFileIdx(self.files.len() as u32);

        let file = SourceFile::from_contents(str, f_idx);
        self.files.push(file);

        Ok(f_idx)
    }

    /// Obtains an immutable reference to the [`SourceFile`]
    /// corresponding to the given source map file indice `idx`.
    ///
    /// Use [`Self::file_mut`] for mutable references!
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::SourceFile;
    /// use calsc_span::map::{SourceMap, SourceMapFileIdx};
    ///
    /// let mut map: SourceMap = SourceMap::new();
    /// let idx: SourceMapFileIdx = map.append_str("meow :3".to_string())
    ///      .expect("Map too big!");
    ///
    /// let myfile: &SourceFile = map.file(idx);
    /// ```
    ///
    pub fn file(&self, idx: SourceMapFileIdx) -> &SourceFile {
        &self.files[idx.into_usize()]
    }

    /// Obtains a mutable reference to the [`SourceFile`]
    /// corresponding to the given source map file indice `idx`.
    ///
    /// Use [`Self::file`] for immutable references!
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::SourceFile;
    /// use calsc_span::map::{SourceMap, SourceMapFileIdx};
    ///
    /// let mut map: SourceMap = SourceMap::new();
    /// let idx: SourceMapFileIdx = map.append_str("meow :3".to_string())
    ///       .expect("Map too big!");
    ///
    /// let myfile: &mut SourceFile = map.file_mut(idx);
    /// ```
    ///
    pub fn file_mut(&mut self, idx: SourceMapFileIdx) -> &mut SourceFile {
        &mut self.files[idx.into_usize()]
    }
}

impl Default for SourceMap {
    fn default() -> Self {
        Self::new()
    }
}

impl SourceMapFileIdx {
    /// Creates a new [`SourceMapFileIdx`] from the given `usize` as the entry indice.
    ///
    /// # Safety
    /// `ind` should refer to a valid [`SourceMap`] indice. Otherwise would cause panics.
    /// Furthermore, `ind` should fit within an [`u32`].
    ///
    pub const unsafe fn from(idx: usize) -> SourceMapFileIdx {
        if idx >= u32::MAX as usize {
            panic!("Index doesn't fit within u32 for Span!");
        }

        SourceMapFileIdx(idx as u32)
    }

    /// Create a new [`SourceMapFileIdx`] from the given [`u32`] as the entry indice.
    ///
    /// # Safety
    /// `ind` should refer to a valid [`SourceMap`] indice. Otherwise would cause panics.
    ///
    pub const unsafe fn from_u32(idx: u32) -> SourceMapFileIdx {
        SourceMapFileIdx(idx)
    }

    /// Obtains the inner value of the [`SourceMapFileIdx`]
    pub const fn into_u32(self) -> u32 {
        self.0
    }

    /// Obtains the inner value of the [`SourceMapFileIdx`] as an [`usize`].
    pub const fn into_usize(self) -> usize {
        self.0 as usize
    }
}

impl From<SourceMapFileIdx> for usize {
    fn from(value: SourceMapFileIdx) -> Self {
        value.0 as usize
    }
}

impl From<SourceMapFileIdx> for u32 {
    fn from(value: SourceMapFileIdx) -> Self {
        value.0
    }
}
