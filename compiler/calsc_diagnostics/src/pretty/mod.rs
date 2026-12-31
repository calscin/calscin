//!
//! Implementation of the *pretty* emitter for the Calscin emitter.
//!
//! This is the main [`DiagnosticEmitter`] used for displaying diagnostics within
//! the terminal.
//!
//! This formats the Diagnostic into a human nicely readable format and prints it out to `stdout`.
//!
//! The given [`Diagnostic`] fed to this emitter will first be transformed into *pretty parts* (defined within the [`parts`] module) and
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
//! See:
//! - [`PrettyEmitter`]
//! - [`DiagnosticEmitter`]
//!
//!

#![allow(
    rustdoc::private_intra_doc_links,
    reason = "This crate will be documented using document-private-items so it is fine"
)]

use calsc_span::ReadSource;
use parts::{Part, Snippet, Text, Title};
use style::style_messages;

use crate::{
    Diagnostic, DiagnosticCode, DiagnosticMessage,
    emit::{DiagnosticEmitContext, DiagnosticEmitter},
    pretty::{parts::PrettiedDiagnostic, rendering::RenderingConfig},
};

use std::{borrow::Cow, io::Write};

pub(crate) mod buff;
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
/// use calsc_span::{SpanContext, ReadSource};
/// use calsc_diagnostics::{emit::DiagnosticEmitContext, pretty::PrettyEmitter};
///
/// let span_ctx = SpanContext::new();
/// let emit_ctx = DiagnosticEmitContext::new(ReadSource::from_map(&span_ctx.source_map));
///
/// let pretty = PrettyEmitter::new(emit_ctx);
/// ```
///
pub struct PrettyEmitter<'ctx> {
    /// The emitting context
    pub(crate) ctx: DiagnosticEmitContext<'ctx>,
}

impl DiagnosticEmitter for PrettyEmitter<'_> {
    fn emit(&self, diag: &Diagnostic) {
        let mut pretty_diagnostics = Vec::with_capacity(1 + diag.children.len());
        let primary_category = diag.code.category.clone();
        let mut snippet_map = Snippet::from_diag_spans(&diag.spans, self);

        let title = Title::from_diagnostic(diag);

        let mut parts = Vec::with_capacity(snippet_map.len() + diag.messages.len());

        snippet_map.drain().for_each(|entry| {
            parts.push(Part::AnnotatedSnippet(entry.1));
        });

        for message in &diag.messages {
            parts.push(Part::Text(Text::from_diag_message(message)))
        }

        pretty_diagnostics.push(PrettiedDiagnostic {
            title,
            primary_cat: primary_category,
            parts,
        });

        for child in &diag.children {
            let msg = if child.messages.iter().any(|msg| msg.has_style()) {
                style_messages(&child.messages)
            } else {
                collect_messages(&child.messages)
            };

            let child_title = Title::new(
                DiagnosticCode::new(None, child.category.clone()),
                Cow::from(msg),
                false,
            );

            let parts = Snippet::from_diag_spans(&child.spans, self)
                .drain()
                .map(|(_, snippet)| Part::AnnotatedSnippet(snippet))
                .collect::<Vec<_>>();

            pretty_diagnostics.push(PrettiedDiagnostic {
                title: child_title,
                primary_cat: child.category.clone(),
                parts,
            });
        }

        let str = self.render(&pretty_diagnostics, &RenderingConfig::normal());

        std::io::stdout()
            .write_all(str.as_bytes())
            .expect("Couldn't write diagnostic to stdout:");

        // If there's at least one diagnostic with a global abort, we shut this compiler down!
        if diag.is_globally_aborting() {
            std::process::exit(1);
        }
    }

    fn file_source<'a>(&'a self) -> ReadSource<'a> {
        self.ctx.spans.clone()
    }
}

impl<'a> PrettyEmitter<'a> {
    /// Creates a new [`PrettyEmitter`] with the given Diagnostic emitting context `ctx`.
    ///
    /// # Example
    /// ```
    /// use calsc_span::{SpanContext, ReadSource};
    /// use calsc_diagnostics::{emit::DiagnosticEmitContext, pretty::PrettyEmitter};
    ///
    /// let span_ctx = SpanContext::new();
    /// let emit_ctx = DiagnosticEmitContext::new(ReadSource::from_map(&span_ctx.source_map));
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

pub(crate) fn collect_messages(messages: &[DiagnosticMessage]) -> String {
    messages.iter().map(|msg| msg.0.as_str()).collect()
}
