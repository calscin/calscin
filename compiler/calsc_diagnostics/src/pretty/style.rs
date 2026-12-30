//!
//! Definitions related to styling within the Prettied emitter.
//!
//! Most styles are represented using *presets* of styles commonly used everywhere [`BufferedStyle`] that are then
//! converted into [`AnsiStyle`].
//!

#[cfg(feature = "ansi_styling")]
use crate::ansi::AnsiStyle;
use crate::pretty::rendering::Decoration;
use crate::{Category, DiagnosticMessage};
use crate::{Level, ansi::AnsiColor};

/// The given styling presets used within the Pretty emitter.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BufferedStyle {
    /// Style for a main header message.
    MainHeaderMsg,

    /// Style for a header message.
    HeaderMsg,

    /// Style for the line and column display.
    LineAndCol,

    /// Style for the line number within the margin.
    LineNum,

    /// Style for some messages.
    Quotation,

    /// Style for annotation underlines of primary type.
    UnderlinePrimary,

    /// Style for annotation underlines of secondary type.
    UnderlineSecondary,

    /// Style for labels of primary type.
    LabelPrimary,

    /// Style for labels of secondary type.
    LabelSecondary,

    /// Default terminal style. Doesn't change anything.
    NoStyle,

    /// Style that is given by the [`Category`] used mainly within Diagnostic titles.
    Level(Category),
}

/// Contains all of the `char` variants for all rendering situations for underlines.
#[derive(Debug, Clone)]
pub(crate) struct UnderlineParts {
    pub style: BufferedStyle,
    pub underline: char,
    pub label_start: char,
    pub vertical_text_line: char,
    pub multiline_vertical: char,
    pub multiline_horizontal: char,
    pub multiline_whole_line: char,
    pub multiline_start_down: char,
    pub bottom_right: char,
    pub top_left: char,
    pub top_right_flat: char,
    pub bottom_left: char,
    pub multiline_end_up: char,
    pub multiline_end_same_line: char,
    pub multiline_bottom_right_with_text: char,
}

impl BufferedStyle {
    /// Checks if the style can be overriden even without specifying `overwrite`.
    #[inline(always)]
    pub const fn is_naturally_overwritable(&self) -> bool {
        matches!(self, Self::NoStyle | Self::Quotation)
    }

    /// Converts the [`BufferedStyle`] into a preset [`AnsiStyle`].
    #[cfg(feature = "ansi_styling")]
    #[inline(always)]
    pub const fn to_ansi(&self, cat: &Category) -> AnsiStyle {
        match self {
            Self::MainHeaderMsg => AnsiStyle::empty().bold(true),
            Self::LineAndCol => AnsiStyle::empty(),
            Self::LineNum => AnsiStyle::new(AnsiColor::BrightCyan).bold(true),
            Self::Quotation => AnsiStyle::empty(),
            Self::UnderlinePrimary | Self::LabelPrimary => cat.to_ansi(),
            Self::UnderlineSecondary | Self::LabelSecondary => {
                AnsiStyle::new(AnsiColor::BrightBlue).bold(true)
            }
            Self::HeaderMsg | Self::NoStyle => AnsiStyle::empty(),
            Self::Level(inner_cat) => inner_cat.to_ansi(),
        }
    }
}

impl Decoration {
    /// Obtains the `char` corresponding to the column seperator.
    pub fn col_seperator(&self) -> char {
        match self {
            Self::Ascii => '|',
            Self::Unicode => '│',
        }
    }

    /// Obtains the `char` corresponding to the note seperator and `is_cont` if
    /// it's not the last one.
    pub fn note_seperator(&self, is_cont: bool) -> &'static str {
        match self {
            Self::Ascii => "= ",
            Self::Unicode if is_cont => "├ ",
            Self::Unicode => "╰ ",
        }
    }

    /// Obtains the `str` corresponding to the suggestion seperator.
    pub fn multi_suggestion_seperator(&self) -> &'static str {
        match self {
            Self::Ascii => "|",
            Self::Unicode => "├╴",
        }
    }

    /// Obtains the `str` corresponding to the file start prefix, potentially changing if it's first and/or alone.
    pub fn file_start(&self, is_first: bool, alone: bool) -> &'static str {
        match self {
            Self::Ascii => "--> ",
            Self::Unicode if is_first && alone => " ─▸ ",
            Self::Unicode if is_first => " ╭▸ ",
            Self::Unicode => " ├▸ ",
        }
    }

    /// Obtains the `str` corresponding to a secondary / context file start
    pub fn secondary_file_start(&self) -> &'static str {
        match self {
            Self::Ascii => "::: ",
            Self::Unicode => " ⸬  ",
        }
    }

    /// Obtains the `str` corresponding to a margin.
    pub fn margin(&self) -> &'static str {
        match self {
            Self::Ascii => "...",
            Self::Unicode => "…",
        }
    }

    /// Obtains the [`UnderlineParts`] corresponding to the underline style whenther the annotation is primary `is_primary` or not.
    pub(crate) fn underline(&self, is_primary: bool) -> UnderlineParts {
        match (self, is_primary) {
            (Self::Ascii, true) => UnderlineParts {
                style: BufferedStyle::UnderlinePrimary,
                underline: '^',
                label_start: '^',
                vertical_text_line: '|',
                multiline_vertical: '|',
                multiline_horizontal: '_',
                multiline_whole_line: '/',
                multiline_start_down: '^',
                bottom_right: '|',
                top_left: ' ',
                top_right_flat: '^',
                bottom_left: '|',
                multiline_end_up: '^',
                multiline_end_same_line: '^',
                multiline_bottom_right_with_text: '|',
            },
            (Self::Ascii, false) => UnderlineParts {
                style: BufferedStyle::UnderlineSecondary,
                underline: '-',
                label_start: '-',
                vertical_text_line: '|',
                multiline_vertical: '|',
                multiline_horizontal: '_',
                multiline_whole_line: '/',
                multiline_start_down: '-',
                bottom_right: '|',
                top_left: ' ',
                top_right_flat: '-',
                bottom_left: '|',
                multiline_end_up: '-',
                multiline_end_same_line: '-',
                multiline_bottom_right_with_text: '|',
            },
            (Self::Unicode, true) => UnderlineParts {
                style: BufferedStyle::UnderlinePrimary,
                underline: '━',
                label_start: '┯',
                vertical_text_line: '│',
                multiline_vertical: '┃',
                multiline_horizontal: '━',
                multiline_whole_line: '┏',
                multiline_start_down: '╿',
                bottom_right: '┙',
                top_left: '┏',
                top_right_flat: '┛',
                bottom_left: '┗',
                multiline_end_up: '╿',
                multiline_end_same_line: '┛',
                multiline_bottom_right_with_text: '┥',
            },
            (Self::Unicode, false) => UnderlineParts {
                style: BufferedStyle::UnderlineSecondary,
                underline: '─',
                label_start: '┬',
                vertical_text_line: '│',
                multiline_vertical: '│',
                multiline_horizontal: '─',
                multiline_whole_line: '┌',
                multiline_start_down: '│',
                bottom_right: '┘',
                top_left: '┌',
                top_right_flat: '┘',
                bottom_left: '└',
                multiline_end_up: '│',
                multiline_end_same_line: '┘',
                multiline_bottom_right_with_text: '┤',
            },
        }
    }
}

impl Category {
    /// Obtains the preset [`AnsiStyle`] corresponding to the [`Category`].
    #[cfg(feature = "ansi_styling")]
    #[inline(always)]
    pub const fn to_ansi(&self) -> AnsiStyle {
        match self {
            Self::Level(lv) => lv.to_ansi(),
            _ => AnsiStyle::empty(),
        }
    }
}

impl Level {
    /// Obtains the preset [`AnsiStyle`] corresponding to the [`Level`].
    #[cfg(feature = "ansi_styling")]
    #[inline(always)]
    pub const fn to_ansi(&self) -> AnsiStyle {
        match self {
            Self::Error => AnsiStyle::new(AnsiColor::BrightRed).bold(true),
            Self::Warning => AnsiStyle::new(AnsiColor::Yellow).bold(true),
            Self::Info => AnsiStyle::new(AnsiColor::BrightBlue).bold(true),
            Self::Bug => AnsiStyle::new(AnsiColor::BrightMagenta).bold(true),
        }
    }
}

pub(crate) fn style_messages(messages: &[DiagnosticMessage]) -> String {
    messages
        .iter()
        .filter_map(|m| {
            let style = m.1.to_ansi();

            if m.0.is_empty() {
                None
            } else {
                Some(format!("{style}{}{style:#}", m.0))
            }
        })
        .collect()
}
