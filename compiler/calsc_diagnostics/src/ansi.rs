use std::fmt::{self, Display, Write, format};

pub const ANSI_PREFIX: &str = "\x1B[";
pub const ANSI_SUFFIX: char = 'm';

pub const ANSI_BOLD_MODE: usize = 1;
pub const ANSI_ITALIC_MODE: usize = 3;
pub const ANSI_UNDERLINE_MODE: usize = 4;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct AnsiStyle {
    pub foreground: AnsiColor,
    pub background: AnsiColor,
    pub italic: bool,
    pub underline: bool,
    pub bold: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum AnsiColor {
    Black = 0,
    Red = 1,
    Green = 2,
    Yellow = 3,
    Blue = 4,
    Magenta = 5,
    Cyan = 6,
    White = 7,

    // Optimization to avoid using Option
    #[default]
    NoColor,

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
    pub(crate) const OFFSET_FOREGROUND: usize = 30;
    pub(crate) const OFFSET_BACKGROUND: usize = 40;

    #[inline]
    pub const fn is_color(&self) -> bool {
        !matches!(self, Self::NoColor)
    }

    #[inline]
    pub const fn foreground_colid(&self) -> usize {
        *self as usize + Self::OFFSET_FOREGROUND
    }

    #[inline]
    pub const fn background_colid(&self) -> usize {
        *self as usize + Self::OFFSET_BACKGROUND
    }
}

impl AnsiStyle {
    #[inline]
    pub const fn new(color: AnsiColor) -> AnsiStyle {
        Self {
            foreground: color,
            background: AnsiColor::NoColor,
            italic: false,
            bold: false,
            underline: false,
        }
    }

    #[inline]
    pub const fn empty() -> AnsiStyle {
        AnsiStyle {
            foreground: AnsiColor::NoColor,
            background: AnsiColor::NoColor,
            italic: false,
            bold: false,
            underline: false,
        }
    }

    pub fn is_empty(&self) -> bool {
        self == &AnsiStyle::empty()
    }

    pub const fn has_foreground_col(&self) -> bool {
        self.foreground.is_color()
    }

    pub const fn has_background_col(&self) -> bool {
        self.background.is_color()
    }

    pub const fn foreground(mut self, color: AnsiColor) -> AnsiStyle {
        self.foreground = color;
        self
    }

    pub const fn background(mut self, color: AnsiColor) -> AnsiStyle {
        self.background = color;
        self
    }

    pub const fn italic(mut self, italic: bool) -> AnsiStyle {
        self.italic = italic;
        self
    }

    pub const fn bold(mut self, bold: bool) -> AnsiStyle {
        self.bold = bold;
        self
    }

    pub fn start(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return Ok(());
        }

        formatter.write_str(ANSI_PREFIX)?;

        let mut wrote_any_modifier = false;

        if self.has_background_col() {
            wrote_any_modifier = true;

            self.background.background_colid().fmt(formatter)?;
        }

        if self.has_foreground_col() {
            if wrote_any_modifier {
                formatter.write_char(';')?;
            }

            self.foreground.foreground_colid().fmt(formatter)?;
            wrote_any_modifier = true;
        }

        if self.italic {
            if wrote_any_modifier {
                formatter.write_char(';')?;
            }

            ANSI_ITALIC_MODE.fmt(formatter)?;
            wrote_any_modifier = true;
        }

        if self.bold {
            if wrote_any_modifier {
                formatter.write_char(';')?;
            }

            ANSI_BOLD_MODE.fmt(formatter)?;
            wrote_any_modifier = true;
        }

        if self.underline {
            if wrote_any_modifier {
                formatter.write_char(';')?;
            }

            ANSI_UNDERLINE_MODE.fmt(formatter)?;
        }

        formatter.write_char(ANSI_SUFFIX)
    }

    pub fn end(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(ANSI_PREFIX)?;
        formatter.write_char('0')?;
        formatter.write_char(ANSI_SUFFIX)
    }
}

impl Display for AnsiStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            self.end(f)
        } else {
            self.start(f)
        }
    }
}
