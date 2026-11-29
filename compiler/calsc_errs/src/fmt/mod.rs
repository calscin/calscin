//! Implements formatting for diagnostics, also named "Diagnostic rendering".

pub mod ansi;
pub mod codes;
pub mod span;

pub struct DiagnosticFmtContext {}

pub trait DiagnosticFormat {
    fn diagnostic_fmt(
        &self,
        ctx: &DiagnosticFmtContext,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result;
}
