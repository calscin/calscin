//!
//! Implementation of the *pretty* emitter for the Calscin emitter.
//!
//! This is the main [`DiagnosticEmitter`] used for displaying diagnostics within
//! the terminal.
//!
//! This formats the Diagnostic into a human nicely readable format and prints it out to `stdout`.
//!
//! The given [`Diagnostic`] fed to this emitter will first be transformed into *pretty parts* (defined within the [`part`] module) and
//! their given spans will be converted to real positions within the corresponding [`SourceFile`](calsc_span::file::SourceFile).
//!
//! The parts then go into a preprocessing, such process being handled within the [`preproc`] module.
//! Furthermore, line annotations are expanded with the [`SourceFile`](calsc_span::file::SourceFile) using the [`lines::PrettiedEmitSourceMap`] trait.
//!
//! Rendering uses a buffer which stores a collection of lines to be rendered at the end of rendering, such buffer is defined within [`buff`].
//! The styling applied upon rendering is mainly defined within [`style`] or [`crate::ansi`].
//!
//! # Example
//! It allows the rendering of errors such as follows (with Unicode decorations):
//! ```text
//! error[E194]: Value coerced while coercions are disabled!
//!   ╭▸ example.txt:2:28
//!   │
//!0 │ @no_coerce
//!   │ ────────── Coercions are disabled here using `@no_coerce`
//!1 │ fn test() {
//!2 │     let var: usize = 32;
//!   │     ━━━━━━━━┬──────━━━┬┬
//!   │             │         ││
//!   │             │         │Value doesn't have explicit type!
//!   │             │         Value attempted coercion
//!   │             Variable type defined here
//!   │
//!   ╰ info: Remove the `@no_coerce` directive or append `_usize` to the literal to enforce it's type
//! ```
//!
//! Or with ASCII:
//! ```text
//! error[E194]: Value coerced while coercions are disabled!
//!  --> example.txt:2:28
//!   |
//! 0 | @no_coerce
//!   | ---------- Coercions are disabled here using `@no_coerce`
//! 1 | fn test() {
//! 2 |     let var: usize = 32;
//!   |     ^^^^^^^^-------^^^--
//!   |             |         ||
//!   |             |         |Value doesn't have explicit type!
//!   |             |         Value attempted coercion
//!   |             Variable type defined here
//!   |
//!   = info: Remove the `@no_coerce` directive or append `_usize` to the literal to enforce it's type
//! ```
//!
//! # Usage
//! Using the Pretty emitter mainly revolves on creating a [`PrettyEmitter`] with a given [`DiagnosticEmitContext`]
//! then simply using the emitter with the [`DiagnosticEmitter`] trait.
//!
//! Note that this emitter might require [`SourceFile::complete_lines`](calsc_span::file::SourceFile::complete_lines) when
//! the lexer is not directly used (because the Pretty emitter might need forward lines).
//!
//! See:
//! - [`PrettyEmitter`]
//! - [`DiagnosticEmitter`]
//!
//!

use crate::{
    Diagnostic,
    emit::{DiagnosticEmitContext, DiagnosticEmitter, TrueEmitter},
    pretty::{parts::PrettiedDiagnostic, rendering::RenderingConfig},
};

use std::io::Write;

pub mod buff;
pub(crate) mod lines;
pub mod parts;
pub(crate) mod preproc;
pub mod rendering;
pub mod style;
pub(crate) mod title;

/// The corresponding emitter for the description introduced within the [`crate::pretty`] module.
/// `'ctx` represents the lifetime of the given [`DiagnosticEmitContext`].
///
/// The main usage of this struct is to be used with the corresponding [`DiagnosticEmitter`] implementation.
///
/// # Example
/// ```
/// use calsc_span::{SpanContext};
/// use calsc_diagnostics::{emit::DiagnosticEmitContext, pretty::PrettyEmitter};
///
/// let span_ctx = SpanContext::new();
/// let emit_ctx = DiagnosticEmitContext::new(&span_ctx);
///
/// let pretty = PrettyEmitter::new(emit_ctx);
/// ```
///
pub struct PrettyEmitter<'ctx> {
    /// The emitting context
    pub(crate) ctx: DiagnosticEmitContext<'ctx>,
}

impl DiagnosticEmitter for PrettyEmitter<'_> {
    fn emit(&self, diags: &[Diagnostic]) {
        let has_global_abort = diags.iter().any(|d| d.is_globally_aborting());

        let prettied_vec: Vec<PrettiedDiagnostic<'_>> = diags
            .iter()
            .map(|diag| PrettiedDiagnostic::from_diagnostic(diag, self))
            .collect();

        let str = self.render(&prettied_vec, &RenderingConfig::normal());

        std::io::stdout()
            .write_all(str.as_bytes())
            .expect("Couldn't write diagnostic to stdout:");

        // If there's at least one diagnostic with a global abort, we shut this compiler down!
        if has_global_abort {
            std::process::exit(1);
        }
    }
}

impl<'a> TrueEmitter<'a> for PrettyEmitter<'a> {
    fn new(ctx: DiagnosticEmitContext<'a>) -> PrettyEmitter<'a> {
        PrettyEmitter { ctx }
    }
}

impl<'a> PrettyEmitter<'a> {
    /// Creates a new [`PrettyEmitter`] with the given Diagnostic emitting context `ctx`.
    ///
    /// # Example
    /// ```
    /// use calsc_span::{SpanContext};
    /// use calsc_diagnostics::{emit::DiagnosticEmitContext, pretty::PrettyEmitter};
    ///
    /// let span_ctx = SpanContext::new();
    /// let emit_ctx = DiagnosticEmitContext::new(&span_ctx);
    ///
    /// let pretty = PrettyEmitter::new(emit_ctx);
    /// ```
    ///
    pub fn new(ctx: DiagnosticEmitContext<'a>) -> PrettyEmitter<'a> {
        Self { ctx }
    }
}

/// Checks if the positions overlap (whilst being potentially `inclusive` or not).
///
/// # Example
/// ```
/// use calsc_diagnostics::pretty::overlaps;
///
/// assert!(overlaps(1, 5, 4, 6, false));
/// ```
///
#[inline(always)]
pub fn overlaps(
    a_start: usize,
    a_end: usize,
    b_start: usize,
    b_end: usize,
    inclusive: bool,
) -> bool {
    let extra = usize::from(inclusive);

    (b_start..b_end + extra).contains(&a_start) || (a_start..a_end + extra).contains(&b_start)
}

/// Counts the amount of digits (radix of `10`) within the given [`usize`].
///
/// If the given [`Option<usize>`] is [`None`], this function returns `0`,
/// if not it counts the digits within the provided number (with ceiling rounding).
///
/// # Example
/// ```
/// use calsc_diagnostics::pretty::num_decimal_digits;
///
/// assert_eq!(num_decimal_digits(None), 0);
/// assert_eq!(num_decimal_digits(Some(10)), 2);
/// ```
///
pub fn num_decimal_digits(num: Option<usize>) -> usize {
    let Some(num) = num else {
        return 0;
    };

    num.ilog10() as usize + 1
}

/// Simply counts the total width of the given `str`.
///
/// This currently doesn't handle complex characters,
/// only `\t` has a different width (`4` width) than any other character (`1` width)
///
/// # Example
/// ```
/// use calsc_diagnostics::pretty::str_width;
///
/// assert_eq!(str_width("hello world!"), 12);
/// assert_eq!(str_width("hello\tworld!"), 15);
/// ```
///
pub fn str_width(s: &str) -> usize {
    s.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

/// Similar to [`str_width`] but counts the width of a singular char.
///
/// Has the same width behavior as [`str_width`].
///
pub(crate) fn char_width(ch: char) -> usize {
    match ch {
        '\t' => 4,
        _ => 1,
    }
}
