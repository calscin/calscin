//!
//! Definitions for the line buffer used within the pretty rendering.
//!
//! The main buffer used within rendering / formatting is [`PrettyBuffer`]
//! (*yes it's a cute buffer, hence the name*).
//!
//! This buffer provides easy addition of new lines and modifications (in contents and length) of the
//! existing ones.
//!
//! This is mainly used internally and shouldn't really be used outside (*as there should be no need to*).
//!
//! See:
//! - [`PrettyBuffer`]
//! - [`BufferedChar`]f
//!

use crate::{Category, pretty::style::BufferedStyle};
use std::fmt::Write;

/// The main line *buffer* used within the [`crate::pretty`] emitter.
///
/// The main purpose of this buffer is to store all of the lines into an easily expandable and modifiable manner.
///
/// This buffer also implements numerous utilities such as [`Self::ensure_enough_lines`], [`Self::ensure_wide_line`] for forced expansion
/// and [`Self::put_char`], [`Self::put_str`], [`Self::append`] for content modification / addition.
///
#[derive(Default)]
pub struct PrettyBuffer {
    /// The stored lines contained within the buffer.
    /// These are currently stored as [`Vec`] in order to allow for easy modification, a nicer form might take
    /// place here if needs to be.
    lines: Vec<Vec<BufferedChar>>,
}

/// A char within a buffer (usually [`PrettyBuffer`]).
/// Such `char` contains an equivalent [`char`] and a rendering style, defined with an [`BufferedStyle`]
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BufferedChar {
    /// The actual character.
    char: char,

    /// The rendering style to apply to such character.
    style: BufferedStyle,
}

impl BufferedChar {
    /// A *style-less* ` ` character as an [`BufferedChar`].
    pub(crate) const SPACE: BufferedChar = BufferedChar::new(' ', BufferedStyle::NoStyle);

    /// Creates a new [`BufferedChar`] with the given `char` and `style`.
    ///
    /// # Example
    /// ```ignore (needs unit testing)
    /// use calsc_diagnostics::pretty::{buff::BufferedChar, style::BufferedStyle};
    ///
    /// let char: BufferedChar = BufferedChar::new('e', BufferedStyle::LabelPrimary);
    /// ```
    ///
    pub const fn new(char: char, style: BufferedStyle) -> BufferedChar {
        Self { char, style }
    }
}

impl PrettyBuffer {
    /// Creates an empty [`PrettyBuffer`] containing no lines at all.
    ///
    /// This doesn't trigger any heap allocation by itself.
    ///
    /// # Example
    /// ```ignore (needs unit testing)
    /// use calsc_diagnostics::pretty::buff::PrettyBuffer;
    ///
    /// let buff: PrettyBuffer = PrettyBuffer::new();
    /// ```
    ///
    pub const fn new() -> PrettyBuffer {
        Self { lines: vec![] }
    }

    /// Ensures that theres enough lines so that `line_count` is a valid indice of the line buffer.
    ///
    /// This only allocates or does anything if `line_count >= self.lines.len()`.
    ///
    /// # Example
    /// ```ignore (needs unit testing)
    /// use calsc_diagnostics::pretty::buff::PrettyBuffer;
    ///
    /// let mut buff: PrettyBuffer = PrettyBuffer::new();
    ///
    /// buff.ensure_enough_lines(2);
    /// ```
    ///
    #[inline]
    pub fn ensure_enough_lines(&mut self, line_count: usize) {
        if line_count >= self.lines.len() {
            self.lines.resize(line_count + 1, Vec::new());
        }
    }

    /// Ensures that the line with the given line indice `line_idx` is wide enough so that
    /// `column` represent a valid column indice within the line, filling the missing chars with [`BufferedChar::SPACE`].
    ///
    /// Calls [`Self::ensure_enough_lines`] within it.
    ///
    /// # Example
    /// ```ignore (needs unit testing)
    /// use calsc_diagnostics::pretty::buff::PrettyBuffer;
    ///
    /// let mut buff: PrettyBuffer = PrettyBuffer::new();
    ///
    /// buff.ensure_wide_line(5, 3);
    /// ```
    ///
    #[inline]
    pub fn ensure_wide_line(&mut self, line_idx: usize, column: usize) {
        self.ensure_enough_lines(line_idx);

        if column >= self.lines[line_idx].len() {
            self.lines[line_idx].resize(column + 1, BufferedChar::SPACE);
        }
    }

    /// Performs the *rendering* of the buffer onto the given [`String`].
    ///
    /// This collapses all of the buffered lines into a single String, applying all rendering styles
    /// using usually ANSI escape codes.
    ///
    pub fn render(&self, str: &mut String, cat: &Category) -> std::fmt::Result {
        let capacity = self.lines.iter().map(|line| line.len()).sum();
        str.reserve(capacity);

        for (i, line) in self.lines.iter().enumerate() {
            for run in line.chunk_by(|a, b| a.style == b.style) {
                let style = run[0].style.to_ansi(cat);

                write!(str, "{style}")?;
                str.extend(run.iter().map(|c| c.char));
                write!(str, "{style:#}")?;
            }

            if i != self.lines.len() - 1 {
                str.push('\n');
            }
        }

        Ok(())
    }

    /// Sets the `char` of the given `column` of the line with line indice `line_idx`
    /// to the given `char` displayed with the given `style`.
    ///
    /// This ensures that the line exists and is wide enough, if needed.
    ///
    pub fn put_char(&mut self, line_idx: usize, column: usize, char: char, style: BufferedStyle) {
        self.ensure_wide_line(line_idx, column);
        self.lines[line_idx][column] = BufferedChar::new(char, style)
    }

    /// Sets *in-place* the given string `str` starting at the given `column` of the line with line indice `line_idx`
    /// displayed with the given `style`.
    ///
    /// This ensures that the line exists and is wide enough, if needed.
    ///
    pub fn put_str(&mut self, line_idx: usize, column: usize, str: &str, style: BufferedStyle) {
        if str.is_empty() {
            return;
        }

        self.ensure_enough_lines(line_idx);
        let line = &mut self.lines[line_idx];

        let new_len = column + str.chars().count();

        if new_len > line.len() {
            line.resize(new_len, BufferedChar::SPACE);
        }

        let line = &mut self.lines[line_idx];

        for (offset, char) in str.chars().enumerate() {
            let column = column + offset;

            line[column] = BufferedChar::new(char, style.clone());
        }
    }

    /// Appends the given `str` at the end of the line with the line indice `line_idx` or creates it if it doesn't exist.
    ///
    /// The string is displayed with the given `style`.
    ///
    pub fn append(&mut self, line_idx: usize, str: &str, style: BufferedStyle) {
        if line_idx >= self.lines.len() {
            self.put_str(line_idx, 0, str, style);
        } else {
            let col = self.lines[line_idx].len();
            self.put_str(line_idx, col, str, style);
        }
    }

    /// Replaces a *range* of column indices (from `start` to `end`) with the contents of the given `str` within
    /// the line with the line indice `line_idx` displayed with style `style`.
    ///
    /// This doesn't do anything if `str` is empty or if `start == end`, `start > line.len()`, `end > line.len()`.
    ///
    pub fn replace(
        &mut self,
        line_idx: usize,
        start: usize,
        end: usize,
        str: &str,
        style: BufferedStyle,
    ) {
        if start == end || str.is_empty() {
            return;
        }

        let line = &self.lines[line_idx];
        if start > line.len() || end > line.len() {
            return;
        }

        self.lines[line_idx].splice(
            start..end,
            str.chars().map(|c| BufferedChar::new(c, style.clone())),
        );
    }

    /// Counts the amount of lines currently contained within the buffer.
    pub fn num_lines(&self) -> usize {
        self.lines.len()
    }

    /// Sets the *style* for all chars within the column indice range (from `col_start` to `col_end`) of the line with
    /// the line indice `line_idx` with `style` potentially overwriting any *non-empty* styles if `overwrite`.
    ///
    pub fn range_set_styling(
        &mut self,
        line_idx: usize,
        col_start: usize,
        col_end: usize,
        style: BufferedStyle,
        overwrite: bool,
    ) {
        if let Some(line) = self.lines.get_mut(line_idx) {
            for col in col_start..col_end {
                if let Some(BufferedChar {
                    style: col_style, ..
                }) = line.get_mut(col)
                    && (overwrite || col_style.is_naturally_overwritable())
                {
                    *col_style = style.clone();
                }
            }
        }
    }

    /// Sets the *style* of singular char located at the provided column `col` within the line with the line indice
    /// `line_idx` with `style`, potentially overwriting *non-empty* styles if `overwrite`.
    pub fn set_styling(
        &mut self,
        line_idx: usize,
        col: usize,
        style: BufferedStyle,
        overwrite: bool,
    ) {
        if let Some(ref mut line) = self.lines.get_mut(line_idx)
            && let Some(BufferedChar { style: sty, .. }) = line.get_mut(col)
            && (overwrite || style.is_naturally_overwritable())
        {
            *sty = style;
        }
    }
}
