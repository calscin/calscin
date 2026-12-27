//!
//! Definition for emitting diagnostics within the Calscin compiler.
//!
//! Common emitters include:
//! - The "pretty emitter" ([`crate::pretty`]).
//!

use calsc_span::SpanContext;

use crate::Diagnostic;

#[cfg(feature = "pretty_emitter")]
use crate::pretty::PrettyEmitter;

/// The emitter type to use for global emitting.
pub type StatelessEmitter<'a> = PrettyEmitter<'a>;

/// An emitter that can take some [`Diagnostic`] and process them.
pub trait DiagnosticEmitter {
    /// Emits a given selection of diagnostics.
    fn emit(&self, diag: &[Diagnostic]);
}

/// The *context* of the Diagnostic emitting.
/// This notably includes useful things that the emitter might need
/// such as the source map to convert *Spans* into real file positions.
///
pub struct DiagnosticEmitContext<'ctx> {
    /// A reference to the span context.
    pub spans: &'ctx SpanContext,
}

pub enum DiagEmit<'a> {
    #[cfg(feature = "pretty_emitter")]
    Pretty(PrettyEmitter<'a>),
}

pub enum EmitterType {
    #[cfg(feature = "pretty_emitter")]
    Pretty,
}

impl<'ctx> DiagnosticEmitContext<'ctx> {
    /// Creates a [`DiagnosticEmitContext`] from the given contextes.
    pub fn new(spans: &'ctx SpanContext) -> DiagnosticEmitContext<'ctx> {
        Self { spans }
    }
}

/// Emits the given [`Diagnostic`] list globally without using any predefined emitter.
/// Please note that this does not work with any Diagnostic containing spans and will cause some panics if
/// still used with them
pub fn global_emit(diags: &[Diagnostic]) {
    let fake_span_ctx = SpanContext::new();
    let fake_ctx = DiagnosticEmitContext::new(&fake_span_ctx);

    let emitter = StatelessEmitter::new(fake_ctx);

    emitter.emit(diags);
}
