use std::default;

pub const ANSI_PREFIX: &str = "\x1B[";
pub const ANSI_SUFFIX: char = 'm';

pub const ANSI_BOLD_MODE: usize = 1;
pub const ANSI_ITALIC_MODE: usize = 3;
pub const ANSI_UNDERLINE_MODE: usize = 4;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct AnsiStyle {
    pub col: AnsiColor,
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
    #[inline]
    pub const fn is_color(&self) -> bool {
        !matches!(self, Self::NoColor)
    }
}

impl AnsiStyle {
    #[inline]
    pub const fn new(color: AnsiColor) -> AnsiStyle {
        Self {
            col: color,
            italic: false,
            bold: false,
            underline: false,
        }
    }

    #[inline]
    pub const fn empty() -> AnsiStyle {
        AnsiStyle {
            col: AnsiColor::NoColor,
            italic: false,
            bold: false,
            underline: false,
        }
    }

    pub const fn has_color(&self) -> bool {
        self.col.is_color()
    }

    pub const fn color(mut self, color: AnsiColor) -> AnsiStyle {
        self.col = color;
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
}
