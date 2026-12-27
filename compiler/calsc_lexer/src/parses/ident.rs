use calsc_diagnostics::Diagnosed;

use crate::{
    iterator::char::LexerCharReader,
    tokens::{Token, TokenKind, idents::parse_ident_kind},
};

/// Parses an identifier within the lexer using the `reader`.
///
/// An indentifier is a block of characters that follow given rules.
/// The first character of the identifier must be either `_` or an ASCII letter.
/// Other characters of the identifier must be either an ASCII alphadecimal character or `_`.
///
pub fn parse_identifier<'contents>(
    reader: &mut LexerCharReader<'contents>,
) -> Diagnosed<Token<'contents>> {
    debug_assert!(
        can_be_ident_start(reader.peek()),
        "The start of the identifier was not a identifier valid startchar"
    );

    let ident_start_pos = reader.pos();
    let cloned_iter = reader.clone().inner_iter();

    let mut ident_end_pos = reader.pos();

    reader.skip(); // Skips the first char to guarantee that the keyword is at least one thing

    while reader.can_read() {
        let peeked = reader.peek();

        if !can_be_ident_char(peeked) {
            ident_end_pos = reader.pos();
            break;
        }

        reader.skip();
    }

    let ident_end_pos_ind: usize = ident_end_pos.into();
    let ident_start_pos_ind: usize = ident_start_pos.into();

    let raw_str = &cloned_iter.inner.as_str()[..ident_end_pos_ind - ident_start_pos_ind];

    let ident_kind = parse_ident_kind!(raw_str);

    Ok(reader.create_tok(TokenKind::Ident(ident_kind), ident_start_pos, ident_end_pos))
}

#[inline]
pub(crate) const fn can_be_ident_start(char: char) -> bool {
    matches!(char, '_' | 'a'..='z' | 'A'..='Z')
}

#[inline]
pub(crate) const fn can_be_ident_char(char: char) -> bool {
    matches!(char, '_' | 'a'..='z' | 'A'..='Z' | '0'..='9')
}
