//! # The Calscin Lexer
//! Crate containing the lexer of the Calscin language / compiler.
//!
//! # Introduction to the Lexer
//! The lexer is used to split the contents of file into *tokens*.
//! Such tokens can be a various amount of things such as literal values, strings or identifiers.
//!
//! # Usage of the lexer
//! The lexer can be used with the [`LexerTokenIterator`](crate::iterator::LexerTokenIterator) iterator. We avoid the usage of heap-allocating containers such as [`Vec`] to limit
//! potentially avoidable overhead, leaving the need to collect all tokens (if needed) to the caller.
//!
//! The lexer can be used with any *char-containing* value (as long as it can convert to [`Chars<_>`](std::str::Chars)) and intentionally doesn't force any heap allocation within the
//! input or output.
//!
//! Assuming you need to tokenize the file `helloworld.txt`, you can use the following:
//!
//! ```no_run
//! use std::fs;
//! use std::str::CharIndices;
//! use calsc_lexer::iterator::char::LexerCharReader;
//! use calsc_span::SpanContext;
//!
//! let mut ctx: SpanContext = SpanContext::new();
//! let fidx = ctx.source_map.append_load("helloworld.txt".into()).unwrap();
//!
//! let file_contents: String = fs::read_to_string("helloworld.txt").unwrap();
//! let file_chars: CharIndices<'_> = file_contents.char_indices();
//!
//! let char_reader: LexerCharReader<'_> = LexerCharReader::new(file_chars, fidx);
//! ```
//!
//! The token iterators can then be used as classical iterators (trough the [`Iterator`] trait), or with custom utilities
//! (such as [`peek_token_opt`](crate::iterator::LexerTokenIterator::peek_token_opt) for peeking).
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]

use calsc_diagnostics::emit as emit_macro;

use calsc_diagnostics::Diagnosed;
use calsc_proc_macros::Diagnostic;
use calsc_span::Span;

pub mod diagnostics;
pub mod parses;
pub mod tokens;

pub mod iterator;
pub(crate) mod macros;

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
pub struct WideFileBug {}

pub(crate) fn try_create_span(start: u32, len: u32) -> Diagnosed<Span> {
    let span = Span::new(start, len);

    if let Some(span) = span {
        Ok(span)
    } else {
        Err(emit_macro!(global WideFileBug{}))
    }
}

pub(crate) fn try_create_span_begin_end(begin: u32, end: u32) -> Diagnosed<Span> {
    let span = Span::from_start_end(begin, end);

    if let Some(span) = span {
        Ok(span)
    } else {
        Err(emit_macro!(global WideFileBug{}))
    }
}
