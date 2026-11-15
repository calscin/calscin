use std::str::Chars;

use crate::{
    iterator::char::LexerCharReader,
    parses::num::parse_number,
    tokens::{Token, TokenKind, parse_token_kind},
};

pub(crate) mod char;

#[derive(Clone)]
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

    pub fn peek_token_opt(&self) -> Option<Token<'contents>> {
        let mut cloned = self.clone();

        cloned.read_token_opt()
    }

    pub fn peek_token_opt_n(&self, n: usize) -> Option<Token<'contents>> {
        let mut cloned = self.clone();

        for _ in 0..n {
            let opt = cloned.read_token_opt(); // Skip token

            if opt.is_none() {
                return None;
            }
        }

        cloned.read_token_opt()
    }

    pub fn read_token_opt(&mut self) -> Option<Token<'contents>> {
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

        if peek_result.is_ascii_digit()
            || (peek_result == '-'
                && self
                    .char_it
                    .peek_n::<1>()
                    .is_some_and(|inner| inner.is_ascii_digit()))
        {
            let tok = parse_number(&mut self.char_it);

            return Some(tok);
        }

        panic!("Invalid token!")
    }
}

impl<'contents> Iterator for LexerTokenIterator<'contents> {
    type Item = Token<'contents>;

    #[inline]
    fn next(&mut self) -> Option<Token<'contents>> {
        self.read_token_opt()
    }
}
