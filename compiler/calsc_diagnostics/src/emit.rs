//!
//! Definition for emitting diagnostics within the Calscin compiler.
//!
//! Common emitters include:
//! - The "pretty emitter" ([`crate::emitter`]).
//!

use calsc_span::SpanContext;

use crate::Diagnostic;

/// An emitter that can take some [`Diagnostic`] and process them.
pub trait DiagnosticEmitter {
    /// Emits a given selection of diagnostics.
    fn emit(&self, diag: &[&Diagnostic]);
}

/// The *context* of the Diagnostic emitting.
/// This notably includes useful things that the emitter might need
/// such as the source map to convert *Spans* into real file positions.
///
pub struct DiagnosticEmitContext<'ctx> {
    /// A reference to the span context.
    pub spans: &'ctx SpanContext,
}

impl<'ctx> DiagnosticEmitContext<'ctx> {
    /// Creates a [`DiagnosticEmitContext`] from the given contextes.
    pub fn new(spans: &'ctx SpanContext) -> DiagnosticEmitContext<'ctx> {
        Self { spans }
    }
}
