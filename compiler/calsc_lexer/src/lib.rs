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
//! use calsc_lexer::iterator::LexerTokenIterator;
//!
//! let file_contents = std::fs::read_to_string("helloworld.txt").unwrap();
//! let file_chars = file_contents.char_indices();
//!
//! let iterator = LexerTokenIterator::new(file_chars);
//! ```
//!
//! The token iterators can then be used as classical iterators (trough the [`Iterator`] trait), or with custom utilities
//! (such as [`peek_token_opt`](crate::iterator::LexerTokenIterator::peek_token_opt) for peeking).
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]

use calsc_errs::{SpanContext, file_map::FileMapFileIdx};

pub mod parses;
pub mod tokens;

pub mod iterator;
pub(crate) mod macros;

pub use crate::iterator::{PureTokenIterator, TokenIterator, point::LexerPoint};

pub struct LexerContext<'ctx> {
    pub span_ctx: &'ctx mut SpanContext,
    pub span_file_idx: FileMapFileIdx,
}
