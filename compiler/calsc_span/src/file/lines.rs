//!
//! Definitions related to line handling / metadata within spanned files / source files.
//!
//! This mainly defines [`FileLines`], a container for line metadata within a file
//! and [`SpanLine`] which represents the metadata of a single line of source file.
//!

use crate::{BytePos, FilePos};

/// The initial *starting* line.
/// Is just a line that starts at indice `0`.
pub const START_LINE: SpanLine = SpanLine::new(BytePos(0));

/// Represents the metadata of a single source file line.
///
/// This notably contains the starting indice of the line,
/// allowing the convertion of `indice -> line and column`
/// efficiently.
///
#[derive(Debug)]
pub struct SpanLine {
    /// The starting indice of the line.
    pub start: BytePos,
}

/// The container for the line metadata of the span / source file.
///
/// This mostly contains multiple [`SpanLine`] and has two given states.
/// These states are:
/// - Incomplete
/// - Complete
///
/// # Lexer Optimizations
/// In order to optimize metadata handling for source files, instead of manually updating line metadata at the start of the complier,
/// we instruct the lexer to add metadata when it can and only fully load everything (turning this instance into **Complete**) whenever necessary.
///
///
#[derive(Debug)]
pub struct FileLines {
    pub(crate) lines: Vec<SpanLine>,
    is_completed: bool,
}

impl FileLines {
    /// Creates a new line metadata container.
    ///
    /// Upon it's creation, the [`FileLines`] only contains **one** line,
    /// it is named the starting line ([`START_LINE`]).
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::FileLines;
    ///
    /// let lines: FileLines = FileLines::new();
    /// ```
    ///
    #[inline]
    pub fn new() -> FileLines {
        Self {
            lines: vec![START_LINE],
            is_completed: false,
        }
    }

    /// Appends a [`SpanLine`] (individual line metadata) to the line container.
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::{FileLines, SpanLine};
    ///
    /// let mut lines: FileLines = FileLines::new();
    /// lines.append_line(SpanLine::new(1.into()));
    /// ```
    ///
    #[inline]
    pub fn append_line(&mut self, line: SpanLine) {
        self.lines.push(line);
    }

    /// Lookups through the stored line metadata to find the
    /// line indice corresponding to the given `pos` byte indice.
    ///
    /// # Returns
    /// This function returns `None` when no line metadata is stored or
    /// when we are querying the last line on an **incomplete** [`FileLines`].
    /// This is the case for accuracy purposes.
    ///
    /// View [`SourceFile::complete_lines`](calsc_span::file::SourceFile::complete_lines) if
    /// needed.
    ///
    /// # Example
    /// ```dont_run
    /// use calsc_span::file::FileLines;
    ///
    /// let mut lines: FileLines = FileLines::new();
    /// assert_eq!(lines.search(BytePos(0)), None);
    /// ```
    ///
    #[inline]
    pub fn search(&self, pos: BytePos) -> Option<FilePos> {
        if self.lines.is_empty() {
            return None;
        }

        let line_idx = self.lines.partition_point(|line| line.start <= pos) - 1;

        if line_idx == self.lines.len() - 1 && !self.is_completed {
            return None; // Require to have the next to line to truly know when it ends.
        }

        let line_col = pos - self.lines[line_idx].start;

        Some(FilePos::new_simple(
            line_idx,
            line_col.0 as usize,
            pos.0 as usize,
        ))
    }

    /// Queries the starting `byte` indice for the given line indice.
    ///
    /// # Panics
    /// This panics when `line_idx >= self.lines.len()`
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::FileLines;
    ///
    /// let mut lines: FileLines = FileLines::new();
    /// assert_eq!(lines.line_start(0), 0.into());
    /// ```
    ///
    #[inline]
    pub fn line_start(&self, line_idx: usize) -> BytePos {
        self.lines[line_idx].start
    }

    /// Queries the ending `byte` indice for the given line indice.
    ///
    /// # Returns
    /// This returns [`None`] when either the current or next line are out of bounds
    /// from the currently stored metadata.
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::FileLines;
    ///
    /// let mut lines: FileLines = FileLines::new();
    /// assert_eq!(lines.line_end(0), None);
    /// ```
    ///
    #[inline]
    pub fn line_end(&self, line_idx: usize) -> Option<BytePos> {
        if self.lines.len() <= line_idx + 1 {
            return None;
        }

        let end = self.lines[line_idx + 1].start - 1;

        Some(end)
    }

    /// Checks if the line metadata is explicitly said to be complete.
    /// This flag will usually be set by either:
    /// - [`SourceFile::complete_lines`](calsc_span::file::SourceFile::complete_lines)
    /// - The lexer
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::FileLines;
    ///
    /// let mut lines: FileLines = FileLines::new();
    ///
    /// assert!(!lines.is_complete());
    /// ```
    ///
    #[inline]
    pub const fn is_complete(&self) -> bool {
        self.is_completed
    }

    /// Marks this line metadata to be fully complete and to be treated as such.
    ///
    /// Using this when the metadata isn't actually finished isn't allowed
    /// and will probably cause UB.
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::FileLines;
    ///
    /// let mut lines: FileLines = FileLines::new();
    ///
    /// lines.complete();
    /// ```
    ///
    #[inline]
    pub const fn complete(&mut self) {
        debug_assert!(
            !self.is_completed,
            "Attempted to complete already-completed FileLines"
        );

        self.is_completed = true;
    }

    /// Obtains the inner contained lines as a [`SpanLine`] slice.
    pub fn lines(&self) -> &[SpanLine] {
        &self.lines
    }
}

impl Default for FileLines {
    fn default() -> Self {
        Self::new()
    }
}

impl SpanLine {
    /// Creates a new single line metadata ([`SpanLine`])
    /// with the given `start` byte indice starting position.
    ///
    /// # Example
    /// ```
    /// use calsc_span::file::SpanLine;
    ///
    /// let mut line: SpanLine = SpanLine::new(15.into());
    /// ```
    ///
    #[inline]
    pub const fn new(start: BytePos) -> SpanLine {
        Self { start }
    }
}
