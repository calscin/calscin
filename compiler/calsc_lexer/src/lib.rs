//! # The Calscin Lexer
//! Crate containing the lexer of the Calscin language / compiler.
//!
//! # Introduction to the Lexer
//! The lexer is used to split the contents of file into *tokens*.
//! Such tokens can be a various amount of things such as literal values, strings or identifiers.
//!
//! # Usage of the lexer
//! The lexer can be used with [`Lexer`] or [`PureLexer`]. The [`Lexer`] struct is the traditional lexer that emits every Diagnostic it gets.
//! [`PureLexer`] simply returns the potential Diagnostic and doesn't emit it. The one to use outside is mainly [`Lexer`] except if required.
//!
//! The lexer is mainly designed to work with the **Spanning** system of the compiler. Hence why the main way to create a lexer is simply using a
//! [`SourceFile`](calsc_span::SourceFile). For example to use the lexer on the file `hello.txt`, you can do as follows:
//! ```no_run
//! use calsc_lexer::Lexer;
//! use calsc_span::{SpanContext, SourceFile, SourceMapFileIdx};
//! use calsc_diagnostics::emit::DiagEmit;
//!
//! let mut ctx: SpanContext = SpanContext::new();
//!
//! // Load our file and add it onto the source map
//! let f_idx: SourceMapFileIdx = ctx.source_map.append_load("hello.txt".into())
//!     .expect("Couldn't load!");
//!
//! // Grab a reference to the file
//! let file: &SourceFile = ctx.source_map.file(f_idx);
//!
//! // Create the lexer with the reference
//! let lexer: Lexer<'_> = Lexer::new(file, DiagEmit::debug());
//! ```
//!
//! Then, in order to use a [`Lexer`] to obtain the given Lexer tokens, you can simply use the [`Iterator`] trait on [`Lexer`].
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]
#![warn(missing_docs)]

use calsc_diagnostics::emit as emit_macro;

use calsc_proc_macros::Diagnostic;
use calsc_span::{SourceMapFileIdx, Span};

pub(crate) mod diagnostics;
pub mod lexer;
pub(crate) mod parses;
pub mod tokens;

pub mod iterator;
pub(crate) mod macros;

// Re-exports

pub use lexer::{Lexer, PureLexer};

#[derive(Diagnostic)]
#[code(id = 999, category(bug))]
#[title = "More than 4294967296 bytes (2^32) bytes in this file!"]
#[message(
    msg = "This causes the spanning system to fail fitting such position in a layout",
    category(info)
)]
#[message(
    msg = "If this is ever a problem, consider an alternative project structure :3",
    category(bug)
)]
pub(crate) struct WideFileBug {}

/// Attempts creating a [`Span`] given the starting index and the size, if the creation fails
/// (that no layout fits the given indice and size) emits globally a bug, causing the compiler to
/// crash.
///
/// # Safety
/// This is safe under the assumption that Lexer files are under 2^32 bytes.
///
pub(crate) fn try_create_span(start: u32, len: u32, source: SourceMapFileIdx) -> Span {
    let span = Span::new(start, len, source);

    if let Some(span) = span {
        span
    } else {
        emit_macro!(blind WideFileBug{});
    }
}
