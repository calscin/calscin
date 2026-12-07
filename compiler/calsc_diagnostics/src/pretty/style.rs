use crate::Category;
#[cfg(feature = "ansi_styling")]
use crate::ansi::AnsiStyle;
use crate::pretty::rendering::Decoration;
use crate::{Level, ansi::AnsiColor};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BufferedStyle {
    MainHeaderMsg,
    HeaderMsg,
    LineAndCol,
    LineNum,
    Quotation,
    UnderlinePrimary,
    UnderlineSecondary,
    LabelPrimary,
    LabelSecondary,
    NoStyle,
    Level(Category),
}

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
    #[inline(always)]
    pub const fn is_naturally_overwritable(&self) -> bool {
        matches!(self, Self::NoStyle | Self::Quotation)
    }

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
    pub fn col_seperator(&self) -> char {
        match self {
            Self::Ascii => '|',
            Self::Unicode => '│',
        }
    }

    pub fn note_seperator(&self, is_cont: bool) -> &'static str {
        match self {
            Self::Ascii => "= ",
            Self::Unicode if is_cont => "├ ",
            Self::Unicode => "╰ ",
        }
    }

    pub fn multi_suggestion_seperator(&self) -> &'static str {
        match self {
            Self::Ascii => "|",
            Self::Unicode => "├╴",
        }
    }

    pub fn file_start(&self, is_first: bool, alone: bool) -> &'static str {
        match self {
            Self::Ascii => "--> ",
            Self::Unicode if is_first && alone => " ─▸ ",
            Self::Unicode if is_first => " ╭▸ ",
            Self::Unicode => " ├▸ ",
        }
    }

    pub fn secondary_file_start(&self) -> &'static str {
        match self {
            Self::Ascii => "::: ",
            Self::Unicode => " ⸬  ",
        }
    }

    pub fn margin(&self) -> &'static str {
        match self {
            Self::Ascii => "...",
            Self::Unicode => "…",
        }
    }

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
