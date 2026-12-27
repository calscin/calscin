//!
//! Definitions related to files within the spanning system.
//! Usually files here contain their original content (*and said content serves as a source-of-content for all compiler steps*) as well
//! as information like their line bounds.
//!

use crate::{BytePos, SourceMapFileIdx, file::scan::analyze_source};
use std::{fs, io, path::PathBuf};

pub mod lines;
pub mod scan;
pub use lines::{FileLines, SpanLine};

/// A real file position.
#[derive(Debug, Clone, PartialEq)]
pub struct FilePos {
    /// The indice of the line.
    pub line_idx: usize,

    /// The column indice of the position (byte speaking).
    pub byte_column: usize,

    /// The global byte indice of the position.
    pub byte_ind: usize,

    /// The global char indice of the position.
    pub char_ind: usize,
}

/// Represents a source code file.
/// This usually contains the name (*path*) of the file (*optionally*), the contents
/// of the file and other metadata like the line positions.
///
#[derive(Debug)]
pub struct SourceFile {
    /// The name / path of the file.
    ///
    /// This is wrapped within an [`Option`] to potentially allow for non-file code
    /// but might be unecessary.
    ///
    pub name: Option<PathBuf>,

    /// The index of the file within the [`SourceMap`](calsc_span::SourceMap) it is currently stored
    /// within.
    pub file_idx: SourceMapFileIdx,

    /// The loaded contents of the file.
    /// Storing this here avoids having to read the file multiple times,
    /// potentially reducing the IO cost.
    pub contents: String,

    /// The parsed lines of the source code file.
    /// Some calculations are made by the lexer whilst some are made within this crate.
    ///
    /// Check [`FileLines`] for more information about the calculations.
    ///
    pub lines: FileLines,
}

impl SourceFile {
    /// Creates a [`SourceFile`] from a [`String`], assuming it does not come from any file.
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::SourceFile;
    ///
    /// let content: String = "hello world :3".to_string();
    /// let file: SourceFile = SourceFile::from_contents(content);
    /// ```
    ///
    #[deprecated(note = "To be replaced by `from_contents_scan`")]
    pub fn from_contents(contents: String, file_idx: SourceMapFileIdx) -> SourceFile {
        Self {
            name: None,
            contents,
            lines: FileLines::new(),
            file_idx,
        }
    }

    /// Creates a [`SourceFile`] from a [`String`] and treats it as not originating from any file.
    /// Scans it's content to obtain metadata such as line starting indices and
    /// multi byte character positions.
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::SourceFile;
    ///
    /// let content: String = "hello world :3".to_string();
    /// let file: SourceFile = SourceFile::from_contents_scan(content);
    /// ```
    ///
    pub fn from_contents_scan(contents: String, file_idx: SourceMapFileIdx) -> SourceFile {
        let mut lines = FileLines::new();

        analyze_source(&contents, &mut lines);

        Self {
            name: None,
            contents,
            lines,
            file_idx,
        }
    }

    /// Creates a [`SourceFile`] belonging to an actual file! (of path `path`).
    /// This loads the file and then uses the loaded contents as the reference content.
    ///
    /// # Output
    /// This returns an [`Err`] when reading the file failed, it hence returns an [`io::Result`] instead of [`Result`].
    ///
    /// # Example
    /// ```no_run
    /// use calsc_span::file::SourceFile;
    ///
    /// let file: SourceFile = SourceFile::from_file("helloworld.txt".into())
    ///     .expect("Couldn't read helloworld.txt!");
    /// ```
    ///
    #[deprecated(note = "to be replaced by `from_file_scan`")]
    pub fn from_file(path: PathBuf, file_idx: SourceMapFileIdx) -> io::Result<SourceFile> {
        let contents = fs::read_to_string(&path)?;

        Ok(Self {
            name: Some(path),
            contents,
            lines: FileLines::new(),
            file_idx,
        })
    }

    /// Creates a [`SourceFile`] belonging to an actual file (of path `path`).
    /// This loads the file and then use it's contents as the content stored within the [`SourceFile`].
    /// Also scans the contents to obtain metadata such as line starting positions and
    /// multi byte character positions.
    ///
    /// # Output
    /// This returns an [`Err`] when reading the file failed.
    ///
    /// # Example
    /// ```no_run
    /// use calsc_span::file::SourceFile;
    ///
    /// let file: SourceFile = SourceFile::from_file_scan("helloworld.txt".into())
    ///     .expect("File reading failed!");
    /// ```
    ///
    pub fn from_file_scan(path: PathBuf, file_idx: SourceMapFileIdx) -> io::Result<SourceFile> {
        let contents = fs::read_to_string(&path)?;
        let mut lines = FileLines::new();

        analyze_source(&contents, &mut lines);

        Ok(Self {
            name: Some(path),
            contents,
            lines,
            file_idx,
        })
    }

    /// Completes the potentially incomplete [`FileLines`]
    /// by manually parsing the content string instead of relying on the lexer
    /// for a progressive parsing.
    ///
    /// **This function should only be ran if lines aren't complete and will panic if
    /// not done**
    ///
    /// # Example
    /// ```no_run
    /// use calsc_span::file::SourceFile;
    ///
    /// let content: String = "hello world :3".to_string();
    /// let mut file: SourceFile = SourceFile::from_contents(content);
    ///
    /// file.complete_lines();
    /// ```
    ///
    #[deprecated]
    pub fn complete_lines(&mut self) {
        debug_assert!(!self.lines.is_complete());

        let starting_point = self
            .lines
            .lines
            .last()
            .map(|line| line.start)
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

    /// Obtains the [`str`] slice corresponding to the contents of the line with the given indice `line_idx`.
    pub fn line_str(&self, line_idx: usize) -> &str {
        let start_idx = self.lines.line_start(line_idx);
        let end_idx = self
            .lines
            .line_end(line_idx)
            .unwrap_or(BytePos(self.contents.len() as u32));

        &self.contents[start_idx.0 as usize..end_idx.0 as usize]
    }
}

impl FilePos {
    /// Creates a new simple file position where `char_ind == byte_ind`.
    pub fn new_simple(line_idx: usize, column: usize, idx: usize) -> FilePos {
        Self {
            line_idx,
            byte_column: column,
            byte_ind: idx,
            char_ind: idx,
        }
    }

    /// Creates a *normal* file position where `char_int` and `byte_ind` might be different.
    pub fn new(line_idx: usize, byte_column: usize, byte_ind: usize, char_ind: usize) -> FilePos {
        Self {
            line_idx,
            byte_column,
            byte_ind,
            char_ind,
        }
    }

    /// Substract the given amount of columns to the position.
    pub fn sub_column(mut self, sub: usize) -> FilePos {
        self.byte_column = self.byte_column.saturating_sub(sub);
        self.char_ind = self.char_ind.saturating_add(sub);

        self
    }

    /// Add the given amount of columns to the position.
    pub fn add_column(mut self, add: usize) -> FilePos {
        self.byte_column += add;
        self.char_ind += add;

        self
    }

    /// Obtains the column indice (display variant).
    pub fn display_col(&self) -> usize {
        self.byte_column
    }
}
