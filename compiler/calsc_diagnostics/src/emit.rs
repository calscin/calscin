//!
//! Definition for emitting diagnostics within the Calscin compiler.
//!
//! Common emitters include:
//! - The "pretty emitter" ([`crate::pretty`]).
//!

use crate::Diagnostic;
use calsc_span::{ReadOnlySource, SpanContext};

#[cfg(feature = "pretty_emitter")]
use crate::pretty::PrettyEmitter;

/// The emitter type to use for global emitting.
#[cfg(feature = "pretty_emitter")]
#[cfg_attr(doc, doc(cfg(true)))]
pub type StatelessEmitter<'a> = PrettyEmitter<'a>;

#[cfg(not(feature = "pretty_emitter"))]
pub type StatelessEmitter<'a> = DebugEmitter;

/// An emitter that can take some [`Diagnostic`] and process them.
pub trait DiagnosticEmitter {
    /// Emits a given selection of diagnostics.
    fn emit(&self, diag: &[Diagnostic]);
}

/// Enum representing the kinds of emitters available.
#[derive(Debug)]
pub enum DiagEmitterType {
    /// Represents the pretty emitter (defined within [`crate::pretty`]).
    #[cfg(feature = "pretty_emitter")]
    Pretty,

    /// Represents the *fallback* default emitter.
    Debug,
}

/// Enum representing all available emitters.
/// This is mainly used to avoid `dyn` dispatching.
///
/// Naturally this implies that emitters should have the same size. Currently,
/// this limit is set as `32` bytes.
///
pub enum DiagEmitter<'a> {
    /// The pretty emitter ([`crate::pretty`]) enabled by the feature flag `pretty_emitter`.
    ///
    /// This emitter represents the things you will see within the terminal. It is the "fancy" emitter.
    #[cfg(feature = "pretty_emitter")]
    Pretty(PrettyEmitter<'a>),

    /// The debug emitter.
    /// It is mostly an internal / fallback one.
    Debug(DebugEmitter),
}

const _: () = assert!(
    size_of::<DiagEmitter<'_>>() <= 32,
    "DiagEmitter exceeded the 32 bytes limit"
);

/// The *context* of the Diagnostic emitting.
/// This notably includes useful things that the emitter might need
/// such as the source map to convert *Spans* into real file positions.
///
pub struct DiagnosticEmitContext<'ctx> {
    /// A reference to the source file container / "map".
    pub spans: ReadOnlySource<'ctx>,
}

/// A very simple [`DiagnosticEmitter`] that will simply print the [`Debug`] information without
/// relying on any context. It doesn't hold any context unlike most emitters.
///
/// One of it's main purposes is to emit when the `pretty` emitter is not compiled in.
///
/// It is literally equivalent to using [`Debug`] on the given [`&[Diagnostic]`].
pub struct DebugEmitter;

/// Emits the given [`Diagnostic`] list globally without using any predefined emitter.
/// Please note that this does not work with any Diagnostic containing spans and will cause some panics if
/// still used with them
pub fn global_emit(diags: &[Diagnostic]) {
    let fake_ctx = DiagnosticEmitContext::new(ReadOnlySource::Empty);

    let emitter = StatelessEmitter::new(fake_ctx);

    emitter.emit(diags);
}

impl<'ctx> DiagnosticEmitContext<'ctx> {
    /// Creates a [`DiagnosticEmitContext`] from the given contextes.
    pub fn new(spans: ReadOnlySource<'ctx>) -> DiagnosticEmitContext<'ctx> {
        Self { spans }
    }
}

impl DebugEmitter {
    /// *Creates* a new [`DebugEmitter`].
    /// The given `spans` context will be voided and literally doesn't matter at all.
    pub fn new(_spans: &'_ SpanContext) -> DebugEmitter {
        DebugEmitter
    }
}

impl DiagEmitterType {
    /// Creates a new Diagnostic emitter ([`DiagnosticEmitter`]) based on the given `ctx` [`DiagnosticEmitContext`].
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::{DiagnosticEmitContext, emit::DiagEmitter, emit::DiagEmitterType, ReadOnlySource};
    ///
    /// let ctx = DiagnosticEmitContext::new(spans: ReadOnlySource::Empty);
    /// let emitter: DiagEmitter = DiagEmitterType::Debug.create(ctx);
    /// ```
    ///
    pub fn create<'ctx>(&self, ctx: DiagnosticEmitContext<'ctx>) -> DiagEmitter<'ctx> {
        match self {
            #[cfg(feature = "pretty_emitter")]
            Self::Pretty => DiagEmitter::Pretty(PrettyEmitter::new(ctx)),

            Self::Debug => DiagEmitter::Debug(DebugEmitter),
        }
    }
}

impl DiagnosticEmitter for DebugEmitter {
    fn emit(&self, diag: &[Diagnostic]) {
        println!("{diag:?}")
    }
}

impl<'a> DiagnosticEmitter for DiagEmitter<'a> {
    fn emit(&self, diag: &[Diagnostic]) {
        match self {
            #[cfg(feature = "pretty_emitter")]
            Self::Pretty(pretty_emitter) => pretty_emitter.emit(diag),

            Self::Debug(debug_emitter) => debug_emitter.emit(diag),
        }
    }
}
