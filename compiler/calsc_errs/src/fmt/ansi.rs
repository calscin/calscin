//! Definitions for formatting using Ansi colors.

use std::fmt::{Display, Pointer, Write};

pub const ANSI_PREFIX: &'static str = "\x1B[";
pub const ANSI_SUFFIX: &'static str = "m";

pub const ANSI_BOLD_MODE: usize = 1;
pub const ANSI_ITALIC_MODE: usize = 3;
pub const ANSI_UNDERLINE_MODE: usize = 4;

#[derive(Clone, Debug)]
pub struct AnsiStyle {
    pub color: Option<AnsiColor>,
    pub italic: bool,
    pub underline: bool,
    pub bold: bool,
}

pub struct AnsiStyled<K>
where
    K: Display,
{
    pub style: AnsiStyle,
    pub inner: K,
}

#[derive(Clone, Debug)]
pub enum AnsiColor {
    Black = 0,
    Red = 1,
    Green = 2,
    Yellow = 3,
    Blue = 4,
    Magenta = 5,
    Cyan = 6,
    White = 7,

    BrightBlack = 60,
    BrightRed = 61,
    BrightGreen = 62,
    BrightYellow = 63,
    BrightBlue = 64,
    BrightMagenta = 65,
    BrightCyan = 66,
    BrightWhite = 67,
}

impl AnsiColor {
    pub(crate) const FOREGROUND_OFFSET: usize = 30;
    pub(crate) const BACKGROUND_OFFSET: usize = 40;

    pub fn foreground(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let foreground_val = self.clone() as usize + Self::FOREGROUND_OFFSET;

        foreground_val.fmt(f)
    }

    pub fn background(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let background_val = self.clone() as usize + Self::BACKGROUND_OFFSET;

        background_val.fmt(f)
    }
}

impl AnsiStyle {
    pub const fn new(color: AnsiColor) -> Self {
        Self {
            color: Some(color),
            italic: false,
            underline: false,
            bold: false,
        }
    }

    pub const fn colorless() -> Self {
        Self {
            color: None,
            italic: false,
            underline: false,
            bold: false,
        }
    }

    pub const fn italic(mut self, it: bool) -> Self {
        self.italic = it;
        self
    }

    pub const fn underline(mut self, under: bool) -> Self {
        self.underline = under;
        self
    }

    pub const fn bold(mut self, bold: bool) -> Self {
        self.bold = bold;
        self
    }

    pub const fn is_nothing(&self) -> bool {
        self.color.is_none() && !self.bold && !self.italic && !self.underline
    }

    pub(crate) fn start(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_nothing() {
            return Ok(());
        }

        f.write_str(ANSI_PREFIX)?;

        let mut wrote_any_modifier = false;

        if let Some(color) = self.color.as_ref() {
            wrote_any_modifier = true;
            color.fmt(f)?;
        }

        if self.italic {
            if wrote_any_modifier {
                f.write_char(';')?; // Seperator
            }

            ANSI_ITALIC_MODE.fmt(f)?;
            wrote_any_modifier = true;
        }

        if self.bold {
            if wrote_any_modifier {
                f.write_char(';')?; // Seperator
            }

            ANSI_BOLD_MODE.fmt(f)?;
            wrote_any_modifier = true;
        }

        if self.underline {
            if wrote_any_modifier {
                f.write_char(';')?; // Seperator
            }

            ANSI_UNDERLINE_MODE.fmt(f)?;
        }

        f.write_str(ANSI_SUFFIX)
    }

    pub(crate) fn end(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(ANSI_PREFIX)?;
        f.write_char('0')?;
        f.write_str(ANSI_SUFFIX)
    }
}

impl<K: Display> AnsiStyled<K> {
    pub fn new(style: AnsiStyle, inner: K) -> Self {
        Self { style, inner }
    }
}

impl<K: Display> Display for AnsiStyled<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.style.start(f)?;
        self.inner.fmt(f)?;
        self.style.end(f)
    }
}
