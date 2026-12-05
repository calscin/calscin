#[cfg(feature = "ansi_styling")]
use crate::ansi::AnsiStyle;
use crate::code::Category;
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
