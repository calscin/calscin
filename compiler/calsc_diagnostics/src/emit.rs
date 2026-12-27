//!
//! Definition for emitting diagnostics within the Calscin compiler.
//!
//! Common emitters include:
//! - The "pretty emitter" ([`crate::pretty`]).
//!

use std::marker::PhantomData;

use calsc_span::SpanContext;

use crate::Diagnostic;

#[cfg(feature = "pretty_emitter")]
use crate::pretty::PrettyEmitter;

/// The emitter type to use for global emitting.
#[cfg(feature = "pretty_emitter")]
#[cfg_attr(docsrs, doc(cfg(true)))]
pub type StatelessEmitter<'a> = PrettyEmitter<'a>;

/// The emitter type to use for global emitting.
#[cfg(not(feature = "pretty_emitter"))]
#[cfg_attr(docsrs, doc(cfg(true)))]
pub type StatelessEmitter<'a> = DebugEmitter<'a>;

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

/// A very simple emitter that simply prints every Diagnostic using the [`Debug`](std::fmt::Debug) trait.
/// This is mostly a *fallback* emitter.
pub struct DebugEmitter<'a>(PhantomData<&'a ()>);

/// Enum representing available emitters to avoid using dynamic dispatching for
/// emitters.
pub enum DiagEmit<'a> {
    /// The pretty emitter.
    /// It's definition is available in [`crate::pretty`].
    #[cfg(feature = "pretty_emitter")]
    Pretty(PrettyEmitter<'a>),

    /// The debug emitter.
    /// A pretty simple emitter
    Debug(DebugEmitter<'a>),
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

impl<'a> DiagnosticEmitter for DebugEmitter<'a> {
    fn emit(&self, diag: &[Diagnostic]) {
        println!("{diag:?}")
    }
}

impl<'a> DiagnosticEmitter for DiagEmit<'a> {
    fn emit(&self, diag: &[Diagnostic]) {
        match self {
            #[cfg(feature = "pretty_emitter")]
            Self::Pretty(pretty_emitter) => pretty_emitter.emit(diag),

            Self::Debug(debug_emitter) => debug_emitter.emit(diag),
        }
    }
}

impl<'a> DiagEmit<'a> {
    /// Creates a [`DiagEmit`] holding a debug emitter.
    pub fn debug() -> DiagEmit<'a> {
        DiagEmit::Debug(DebugEmitter(PhantomData))
    }

    /// Creates a [`DiagEmit`] holding a pretty emitter.
    #[cfg(feature = "pretty_emitter")]
    pub fn pretty(ctx: DiagnosticEmitContext<'a>) -> DiagEmit<'a> {
        DiagEmit::Pretty(PrettyEmitter::new(ctx))
    }
}
