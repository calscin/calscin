use std::str::Chars;

use crate::{
    iterator::char::LexerCharReader,
    tokens::{Token, TokenKind, parse_token_kind},
};

pub(crate) mod char;

#[repr(transparent)]
pub struct LexerTokenIterator<'contents> {
    char_it: LexerCharReader<'contents>,
}

impl<'contents> LexerTokenIterator<'contents> {
    pub fn new(char_it: Chars<'contents>) -> Self {
        Self {
            char_it: LexerCharReader::new(char_it),
        }
    }
}

impl<'contents> Iterator for LexerTokenIterator<'contents> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        if !self.char_it.can_read() {
            return None;
        }

        let peek_result = self.char_it.peek();

        if peek_result == '\0' {
            return Some(self.char_it.create_tok(TokenKind::EOF));
        }

        if matches!(peek_result, ' ' | '\n' | '\t') {
            self.char_it.skip();
            return self.next();
        }

        // Basic token handling
        if let Some(token_kind) = parse_token_kind!(peek_result) {
            let tok = self.char_it.create_tok(token_kind);
            self.char_it.skip();

            return Some(tok);
        }

        panic!("Invalid token!");
    }
}
