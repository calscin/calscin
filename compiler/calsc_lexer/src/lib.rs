//! # The Calscin Lexer
//! Crate containing the lexer of the Calscin language / compiler.
//!
//! # Introduction to the Lexer
//! The lexer is used to split the contents of file into *tokens*.
//! Such tokens can be a various amount of things such as literal values, strings or identifiers.
//!
//! # Usage of the lexer
//! The lexer can be used with [`LexerTokenIterator`] iterator. This is mainly made to be used by files and related elements.
//!
//! The token iterators can then be used as classical iterators (trough the [`Iterator`] trait), or with custom utilities
//! (such as [`peek_token_opt`](crate::iterator::LexerTokenIterator::peek_token_opt) for peeking).
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]

pub(crate) mod diagnostics;
pub mod parses;
pub mod tokens;

pub mod iterator;
pub(crate) mod macros;

pub use crate::iterator::{LexerTokenIterator, PureTokenIterator};
pub use crate::tokens::{
    Token, TokenKind,
    comments::Comment,
    idents::Ident,
    lits::{FloatingLiteral, IntLiteral, Literal},
};

use calsc_diagnostics::emit as emit_macro;

use calsc_diagnostics::Diagnosed;
use calsc_proc_macros::Diagnostic;
use calsc_span::Span;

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
