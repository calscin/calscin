use crate::{
    Diagnostic,
    fmt::{DiagnosticFormat, ansi::AnsiStyle},
};

pub const DIAG_MESSAGE_STYLE: AnsiStyle = AnsiStyle::colorless().bold(true);

impl DiagnosticFormat for Diagnostic {
    fn diagnostic_fmt(
        &self,
        ctx: &super::DiagnosticEmitContext,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        if let Some(code) = self.code.as_ref() {
            code.diagnostic_fmt(ctx, f)?;
        }

        if !self.messages.is_empty() {
            DIAG_MESSAGE_STYLE.start(f)?;

            if self.code.is_some() {
                f.write_str(": ")?;
            }

            f.write_str(&self.messages[0])?;
            DIAG_MESSAGE_STYLE.end(f)?;
        }

        Ok(())
    }
}
