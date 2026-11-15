//!
//! Parsing of complex elements within the lexer such as numbers and more.
//!

use crate::{
    iterator::char::LexerCharReader,
    tokens::{Token, is_terminating_char},
};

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
) -> Token<'contents> {
    let delimiter_char = const { if CHAR_LITERAL { '\'' } else { '\"' } };

    debug_assert!(
        reader.peek() == delimiter_char,
        "The opening char is not valid for a literal (isChar: {})",
        CHAR_LITERAL
    );

    reader.skip(); // Skip the opening char

    while reader.can_read() {
        let peeked = reader.peek();

        if is_terminating_char(peeked) || peeked == delimiter_char {
            break;
        }
    }

    todo!()
}
