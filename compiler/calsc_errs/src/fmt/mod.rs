//! Implements formatting for diagnostics, also named "Diagnostic rendering".

use crate::DiagnosticEmitContext;

pub mod ansi;
pub mod codes;
pub mod span;

pub trait DiagnosticFormat {
    fn diagnostic_fmt(
        &self,
        ctx: &DiagnosticEmitContext,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result;
}
