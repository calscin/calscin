use crate::{Category, pretty::style::BufferedStyle};
use std::fmt::Write;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BufferedChar {
    char: char,
    style: BufferedStyle,
}

pub struct PrettyBuffer {
    lines: Vec<Vec<BufferedChar>>,
}

impl BufferedChar {
    pub(crate) const SPACE: BufferedChar = BufferedChar::new(' ', BufferedStyle::NoStyle);

    pub const fn new(char: char, style: BufferedStyle) -> BufferedChar {
        Self { char, style }
    }
}

impl PrettyBuffer {
    pub const fn new() -> PrettyBuffer {
        Self { lines: vec![] }
    }

    #[inline]
    fn ensure_enough_lines(&mut self, line_count: usize) {
        if line_count >= self.lines.len() {
            self.lines.resize(line_count + 1, Vec::new());
        }
    }

    #[inline]
    fn ensure_wide_line(&mut self, line_idx: usize, column: usize) {
        self.ensure_enough_lines(line_idx);

        if column >= self.lines[line_idx].len() {
            self.lines[line_idx].resize(column + 1, BufferedChar::SPACE);
        }
    }

    pub(crate) fn render(&self, str: &mut String, cat: &Category) -> std::fmt::Result {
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

    pub(crate) fn put_char(
        &mut self,
        line_idx: usize,
        column: usize,
        char: char,
        style: BufferedStyle,
    ) {
        if line_idx == 1 {
            println!("{} for {char}", core::panic::Location::caller())
        }

        self.ensure_wide_line(line_idx, column);
        self.lines[line_idx][column] = BufferedChar::new(char, style)
    }

    pub(crate) fn put_str(
        &mut self,
        line_idx: usize,
        column: usize,
        str: &str,
        style: BufferedStyle,
    ) {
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

    pub(crate) fn append(&mut self, line_idx: usize, str: &str, style: BufferedStyle) {
        if line_idx >= self.lines.len() {
            self.put_str(line_idx, 0, str, style);
        } else {
            let col = self.lines[line_idx].len();
            self.put_str(line_idx, col, str, style);
        }
    }

    pub(crate) fn replace(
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

    pub(crate) fn num_lines(&self) -> usize {
        self.lines.len()
    }

    pub(crate) fn range_set_styling(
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

    pub(crate) fn set_styling(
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
