//!
//! Definition for emitting diagnostics within the Calscin compiler.
//!
//! Common emitters include:
//! - The "pretty emitter" ([`crate::pretty`]).
//!

use calsc_span::SpanContext;

pub type StatelessEmitter<'a> = PrettyEmitter<'a>;

use crate::{Diagnostic, emit, pretty::PrettyEmitter};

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

pub fn global_emit(diags: &[&Diagnostic]) {
    let fake_span_ctx = SpanContext::new();
    let fake_ctx = DiagnosticEmitContext::new(&fake_span_ctx);

    let emitter = StatelessEmitter::new(fake_ctx);

    emitter.emit(diags);
}
