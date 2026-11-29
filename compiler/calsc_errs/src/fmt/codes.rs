//! Rendering for error codes

pub(crate) const CATEGORYLESS_STYLE: AnsiStyle = AnsiStyle::new(AnsiColor::BrightGreen).bold(true);

use crate::{
    DiagnosticCode, DiagnosticEmitContext, Level,
    fmt::{
        DiagnosticFormat,
        ansi::{AnsiColor, AnsiStyle},
    },
};

impl Level {
    #[inline(always)]
    pub const fn get_style(&self) -> AnsiStyle {
        match self {
            Self::Bug => AnsiStyle::new(AnsiColor::BrightMagenta).bold(true),
            Self::CriticalError | Self::Error => AnsiStyle::new(AnsiColor::BrightRed).bold(true),
            Self::Warning => AnsiStyle::new(AnsiColor::BrightYellow).bold(true),
            Self::Info => AnsiStyle::new(AnsiColor::BrightCyan).bold(true),
        }
    }

    #[inline(always)]
    pub const fn get_fmt_name(&self) -> &'static str {
        match self {
            Self::Bug => "bug",
            Self::CriticalError | Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }
}

impl DiagnosticFormat for DiagnosticCode {
    fn diagnostic_fmt(
        &self,
        _ctx: &DiagnosticEmitContext,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        if let Some(level_category) = self.level_category.as_ref() {
            let style = level_category.get_style();

            style.start(f)?;
            write!(
                f,
                "{}[{}{}]",
                level_category.get_fmt_name(),
                level_category.code_prefix(),
                self.code
            )?;
            style.end(f)
        } else {
            CATEGORYLESS_STYLE.start(f)?;
            write!(f, "diagnostic[D{}]", self.code)?;
            CATEGORYLESS_STYLE.end(f)
        }
    }
}
