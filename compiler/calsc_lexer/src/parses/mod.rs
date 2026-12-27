//!
//! Parsing of complex elements within the lexer such as numbers and more.
//!

use calsc_diagnostics::{Diagnosed, diag_latch, emit};
use calsc_span::SpannedSource;
use calsc_utils::str::PeekableSizedChars;

use crate::{
    diagnostics::MissingCharError,
    iterator::char::{EscapingCharReader, LexerCharReader},
    tokens::{Token, TokenKind, is_terminating_char, lits::Literal},
    try_create_span,
};

pub mod comments;
pub mod ident;
pub mod num;

/// Parses a *text-like* literal such as a string or a char literal within the lexer.
///
/// # Escaping
/// By default, text literals will perform *escaping*, meaning contents like `\n` will be escaped to the
/// newline character instead of being two characters. You can disable this escaping by adding the `e` prefix **before**
/// the starting delimiter.
///
/// # Delimiters
/// A text literal must have a specific "delimiter" character at it's start and at it's end.
///
/// For char literals, the delimiter is `'`, for string literals it is `"`.
///
///
///
pub fn parse_text_literal<'contents, const CHAR_LITERAL: bool>(
    reader: &mut LexerCharReader<'contents>,
) -> Diagnosed<Token<'contents>> {
    diag_latch!({});

    let delimiter_char = const { if CHAR_LITERAL { '\'' } else { '\"' } };

    let text_start_pos = reader.pos();

    debug_assert!(
        reader.peek() == delimiter_char,
        "The opening char is not valid for a literal (isChar: {})",
        CHAR_LITERAL
    );

    reader.skip(); // Skip the opening char

    let content_iter = reader.clone().inner_iter();

    let mut len = 0;

    while reader.can_read() {
        let peeked = reader.peek();

        if is_terminating_char(peeked) || peeked == delimiter_char {
            break;
        }

        reader.skip();

        len += 1;
    }

    let mut content_iter = PeekableSizedChars::new(content_iter, len);

    let lit: Literal<'contents>;

    if const { CHAR_LITERAL } {
        if let Some((char, _)) = content_iter.read_escape_opt(true) {
            lit = Literal::Char(char)
        } else {
            return Err(emit!(delayed MissingCharError::None{}));
        }
    } else {
        lit = Literal::String(content_iter)
    }

    if reader.read_opt() != Some(delimiter_char) {
        let invalid_del_span =
            SpannedSource::new(try_create_span(reader.pos().into(), 1)?, reader.f_idx);

        return Err(
            emit!(delayed MissingCharError::SingleChoice { choice: delimiter_char, span: invalid_del_span }),
        );
    }

    assert_eq!(
        reader.read_opt(),
        Some(delimiter_char),
        "The text literal was not properly closed using the delimiter"
    );

    let text_lit_end = reader.pos();

    Ok(reader.create_tok(TokenKind::Literal(lit), text_start_pos, text_lit_end))
}
