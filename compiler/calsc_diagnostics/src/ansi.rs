//!
//! Utilities to use ANSI escaping (especially for styling).
//! Mainly used within Diagnostic emitting (such as the [`pretty`](crate::pretty) emitter).
//!
//! This might be moved within another crate / module if needs to be.
//!
//! Using ANSI styles with this utility relies on using the [`AnsiStyle`] struct to
//! determine styles and then using the [`Display`] trait to convert such style into
//! valid escape codes (additionally you can use the [`AnsiStyle::start`] and [`AnsiStyle::end`] with a formatter).
//!
//! Lets say we want a bright red bold italic text that says `"haii"`. We can create and apply such style as follows:
//! ```
//! use std::fmt::Display;
//! use calsc_diagnostics::ansi::{AnsiStyle, AnsiColor};
//!
//! // Create the ANSI style.
//! let style: AnsiStyle = AnsiStyle::new(AnsiColor::BrightRed).bold(true).italic(true);
//!
//! // {style} is the start escape code
//! // {style:#} / alternate char is the end escape code.
//! let ourString: String = format!("{style}haii{style:#}");
//!
//! println!("{ourString}"); // will print our styled haii.
//! ```
//!
//! See more:
//! - [`AnsiStyle`]
//!

use std::fmt::{self, Display, Write};

/// The prefix of an ANSI escape code adapted.
pub const ANSI_PREFIX: &str = "\x1B[";

/// The character indicating the end of an ANSI code.
pub const ANSI_SUFFIX: char = 'm';

/// The *integer* mode representing the activation of **bold**.
pub const ANSI_BOLD_MODE: usize = 1;

/// The *integer* mode representing the activation of *italic*.
pub const ANSI_ITALIC_MODE: usize = 3;

/// The *integer* mode representing the activation of __underline__.
pub const ANSI_UNDERLINE_MODE: usize = 4;

/// Storage of styling options appliable by the ANSI escape codes.
/// This include things such as:
/// - Foreground color
/// - Background color
/// - Italic state
/// - Underline state
/// - Bold state
///
/// # Displaying
/// You can display the styles of a [`AnsiStyle`] using either the
/// [`AnsiStyle::start`], [`AnsiStyle::end`] functions to obtain the respective
/// ANSI escape characters or use the [`Display`] trait to display the escape chars.
///
/// You can display the start escape char using `{}` style formatting
/// and the end escape char using `{:#}` style formatting.
///
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AnsiStyle {
    /// The ANSI color of the foreground.
    pub foreground: AnsiColor,

    /// The ANSI color of the foreground.
    pub background: AnsiColor,

    /// Determines if the part should be rendered as italic.
    pub italic: bool,

    /// Determines if the part should be rendered as underline.
    pub underline: bool,

    /// Determines if the part should be rendered as bold.
    pub bold: bool,
}

/// The currently available colors with ANSI escape codes.
///
/// Note that these are only the *simple* ANSI colors.
/// RGB colors aren't supported within this enum as we
/// do not need them.
///
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum AnsiColor {
    /// The black color.
    Black = 0,
    /// The red color.
    Red = 1,
    /// The green color.
    Green = 2,
    /// The yellow color.
    Yellow = 3,
    /// The blue color.
    Blue = 4,
    /// The magenta color.
    Magenta = 5,
    /// the cyan color.
    Cyan = 6,
    /// The white color.
    White = 7,

    /// No enforced color.
    /// This represents the "default" / *current* color state.
    /// Using this color doesn't change the color.
    #[default]
    NoColor,

    /// A light black / gray color.
    BrightBlack = 60,

    /// A light red color.
    BrightRed = 61,

    /// A light green color.
    BrightGreen = 62,

    /// A light yellow color.
    BrightYellow = 63,

    /// A light blue color.
    BrightBlue = 64,

    /// A light magenta color.
    BrightMagenta = 65,

    /// A light cyan color.
    BrightCyan = 66,

    /// A brighter white.
    BrightWhite = 67,
}

impl AnsiColor {
    pub(crate) const OFFSET_FOREGROUND: usize = 30;
    pub(crate) const OFFSET_BACKGROUND: usize = 40;

    /// Checks if the [`AnsiColor`] represent an actual color /
    /// will change the current color.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::ansi::AnsiColor;
    ///
    /// assert!(!AnsiColor::NoColor.is_color());
    /// ```
    ///
    #[inline]
    pub const fn is_color(&self) -> bool {
        !matches!(self, Self::NoColor)
    }

    /// Obtains the ANSI *integer mode* for this color
    /// as a foreground color.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::ansi::AnsiColor;
    ///
    /// assert_eq!(AnsiColor::Black.foreground_colid(), 30);
    /// ```
    ///
    #[inline]
    pub const fn foreground_colid(&self) -> usize {
        *self as usize + Self::OFFSET_FOREGROUND
    }

    /// Obtains the ANSI *integer mode* for this color
    /// as a background color.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::ansi::AnsiColor;
    ///
    /// assert_eq!(AnsiColor::Black.background_colid(), 40);
    /// ```
    #[inline]
    pub const fn background_colid(&self) -> usize {
        *self as usize + Self::OFFSET_BACKGROUND
    }
}

impl AnsiStyle {
    /// Creates a new [`AnsiStyle`] that will have the given `color` as
    /// the foreground color.
    ///
    /// # Example
    /// ```
    /// use std::fmt::Display;
    /// use calsc_diagnostics::ansi::{AnsiStyle, AnsiColor};
    ///
    /// let style: AnsiStyle = AnsiStyle::new(AnsiColor::BrightRed).bold(true).italic(true);
    ///
    /// let ourString: String = format!("{style}haii{style:#}");
    ///
    /// println!("{ourString}");
    /// ```
    ///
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

    /// Creates an [`AnsiStyle`] with no predefined foreground color.
    /// Is similar to using [`AnsiStyle::new`] with [`AnsiColor::NoColor`].
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::ansi::AnsiStyle;
    ///
    /// let style: AnsiStyle = AnsiStyle::empty();
    ///
    /// assert!(style.is_empty());
    /// ```
    ///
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

    /// Checks if the style is *empty*.
    /// An *empty* style refers to styles that do not change anything about
    /// the current layout.
    ///
    /// Using this on [`AnsiStyle::empty`] will always return true.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::ansi::AnsiStyle;
    ///
    /// let style: AnsiStyle = AnsiStyle::empty();
    ///
    /// assert!(style.is_empty());
    /// ```
    ///
    pub fn is_empty(&self) -> bool {
        self == &AnsiStyle::empty()
    }

    /// Checks if this [`AnsiStyle`] has an foreground color.
    ///
    /// This only returns false if the foreground color is
    /// [`AnsiColor::NoColor`].
    ///
    pub const fn has_foreground_col(&self) -> bool {
        self.foreground.is_color()
    }

    /// Checks if this [`AnsiStyle`] has a background color.
    ///
    /// This only returns false if the background color is
    /// [`AnsiColor::NoColor`].
    ///
    pub const fn has_background_col(&self) -> bool {
        self.background.is_color()
    }

    /// Consumes this [`AnsiStyle`] and returns one with the given `color`
    /// as the foreground color.
    pub const fn foreground(mut self, color: AnsiColor) -> AnsiStyle {
        self.foreground = color;
        self
    }

    /// Consumes this [`AnsiStyle`] and returns one with the given `color`
    /// as the background color.
    pub const fn background(mut self, color: AnsiColor) -> AnsiStyle {
        self.background = color;
        self
    }

    /// Consumes this [`AnsiStyle`] and returns one with the given `italic`
    /// state.
    pub const fn italic(mut self, italic: bool) -> AnsiStyle {
        self.italic = italic;
        self
    }

    /// Consumes this [`AnsiStyle`] and returns one with the given `bold`
    /// state.
    pub const fn bold(mut self, bold: bool) -> AnsiStyle {
        self.bold = bold;
        self
    }

    /// Computes the ANSI escaping character to *enable* the ANSI style and
    /// writes it to the given `formatter`.
    ///
    /// # Example
    /// ```
    /// use std::fmt::Display;
    /// use calsc_diagnostics::ansi::AnsiStyle;
    ///
    /// pub struct Test {
    ///     pub style: AnsiStyle,
    /// };
    ///
    /// impl Display for Test {
    ///     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    ///         self.style.start(f)
    ///     }
    /// }
    /// ```
    ///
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

    /// Computes the ANSI reset escaping character for this style.
    ///
    /// Currently this is a global ANSI styling reset.
    ///
    /// # Example
    /// ```
    /// use std::fmt::Display;
    /// use calsc_diagnostics::ansi::AnsiStyle;
    ///
    /// pub struct Test {
    ///     pub style: AnsiStyle,
    /// };
    ///
    /// impl Display for Test {
    ///     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    ///         self.style.end(f)
    ///     }
    /// }
    /// ```
    ///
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
