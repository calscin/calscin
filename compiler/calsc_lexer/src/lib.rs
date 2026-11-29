//! # The Calscin Lexer
//! Crate containing the lexer of the Calscin language / compiler.
//!
//! # Introduction to the Lexer
//! The lexer is used to split the contents of file into *tokens*.
//! Such tokens can be a various amount of things such as literal values, strings or identifiers.
//!
//! # Usage of the lexer
//! The lexer can be used with the [`TokenIterator`] iterator, or the [`PureTokenIterator`] *if you want to avoid ctx updates*.
//! We avoid the usage of heap-allocating containers such as [`Vec`] to limit
//! potentially avoidable overhead, leaving the need to collect all tokens (if needed) to the caller.
//!
//! The lexer can be used with any *char-containing* value (as long as it can convert to [`CharIndices<_>`](std::str::CharIndices)) and intentionally
//! doesn't force any heap allocation within the input or output.
//!
//! # Example
//! Assuming you need to tokenize the file `helloworld.txt`, you can use the following:
//!
//! Using Pure:
//! ```no_run
//! use std::str::CharIndices;
//! use calsc_lexer::PureTokenIterator;
//!
//! let file_contents: String = std::fs::read_to_string("helloworld.txt").unwrap();
//! let file_chars: CharIndices<'_> = file_contents.char_indices();
//!
//! let iterator = PureTokenIterator::new(file_chars);
//! ```
//!
//! Using true iterator:
//! ```no_run
//! use std::str::CharIndices;
//! use calsc_span::{SpanContext, file_map::FileMapFileIdx, file::SpannedFile};
//! use calsc_lexer::{TokenIterator, LexerContext};
//!
//! let mut span_ctx: SpanContext = SpanContext::new();
//! let span_file_idx: FileMapFileIdx = span_ctx.file_map.load_file("helloworld.txt".into())
//!     .expect("Could not load file!");
//!
//! let mut file: &mut SpannedFile = span_ctx.file_map.file_mut(span_file_idx);
//! let mut lexer_ctx: LexerContext<'_, '_> = LexerContext::new(&file.contents, &mut file.lines);
//!
//! let iterator: TokenIterator<'_, '_> = TokenIterator::new(lexer_ctx);
//! ```
//!
//! The token iterators can then be used as classical iterators (trough the [`Iterator`] trait), or with custom utilities
//! (such as [`peek_token_opt`](crate::PureTokenIterator::peek_token_opt) for peeking).
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]

use std::ptr::NonNull;

use calsc_span::{SpanContext, file::lines::FileLines, file_map::FileMapFileIdx};

pub mod parses;
pub mod tokens;

pub mod iterator;
pub(crate) mod macros;

pub use crate::iterator::{PureTokenIterator, TokenIterator, point::LexerPoint};

pub struct LexerContext<'tokens, 'ctx> {
    pub(crate) contents: &'tokens str,
    pub(crate) spanned_line_vec: &'ctx mut FileLines,
    pub(crate) span_ctx: NonNull<SpanContext>,
    pub(crate) file_idx: FileMapFileIdx,
}

impl<'tokens, 'ctx, 'span> LexerContext<'tokens, 'ctx> {
    pub fn new(
        contents: &'tokens str,
        spanned_line_vec: &'ctx mut FileLines,
        span_ctx: NonNull<SpanContext>,
        file_idx: FileMapFileIdx,
    ) -> Self {
        Self {
            contents,
            spanned_line_vec,
            span_ctx,
            file_idx,
        }
    }
}
