//!
//! Definitions for the actual lexer and it's usages within the Calscin compiler.
//!

use calsc_span::{SourceMapFileIdx, file::SourceFile};

use crate::{
    iterator::char::LexerCharReader,
    parses::{
        comments::parse_comment, ident::parse_identifier, num::parse_number, parse_text_literal,
    },
    tokens::{Token, TokenKind, parse_token_kind},
};

pub struct Lexer<'a> {
    pub(crate) char_iter: LexerCharReader<'a>,

    pub(crate) file: &'a SourceFile,
}

impl<'a> Lexer<'a> {
    pub fn new(file: &'a SourceFile, f_idx: SourceMapFileIdx) -> Lexer<'a> {
        Self {
            char_iter: LexerCharReader::new(file.contents.char_indices(), f_idx),
            file,
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        if !self.char_iter.can_read() {
            return None;
        }

        let peek_result = self.char_iter.peek();

        match peek_result {
            '\0' => {
                let curr = self.char_iter.pos();
                Some(self.char_iter.create_tok(TokenKind::EOF, curr, curr))
            }

            ' ' => {
                self.char_iter.read();
                self.next()
            }

            '0'..='9' | '-'
                if peek_result != '-'
                    || self
                        .char_iter
                        .peek_n::<1>()
                        .is_some_and(|i| i.is_ascii_digit()) =>
            {
                let tok = parse_number(&mut self.char_iter);

                Some(todo!())
            }

            '-' => {
                let start = self.char_iter.pos();
                self.char_iter.skip();
                let end = self.char_iter.pos();

                Some(self.char_iter.create_tok(TokenKind::Minus, start, end))
            }

            '\'' => {
                let tok = parse_text_literal::<true>(&mut self.char_iter);

                Some(todo!())
            }

            '\"' => {
                let tok = parse_text_literal::<false>(&mut self.char_iter);

                Some(todo!())
            }

            'e' if self.char_iter.peek_n::<1>() == Some('\'') => {
                let tok = parse_text_literal::<true>(&mut self.char_iter);

                Some(todo!())
            }

            'e' if self.char_iter.peek_n::<1>() == Some('\"') => {
                let tok = parse_text_literal::<false>(&mut self.char_iter);

                Some(todo!())
            }

            // Ident
            '_' | 'a'..='z' | 'A'..='Z' => {
                let tok = parse_identifier(&mut self.char_iter);

                Some(todo!())
            }

            '/' | '@'
                if self.char_iter.peek_n::<1>() == Some('/')
                    && matches!(self.char_iter.peek_n::<2>(), Some('/') | Some('<')) =>
            {
                let tok = parse_comment(&mut self.char_iter);

                Some(todo!())
            }

            '/' => {
                let start = self.char_iter.pos();
                self.char_iter.skip();
                let end = self.char_iter.pos();

                Some(self.char_iter.create_tok(TokenKind::Slash, start, end))
            }

            '@' => {
                let start = self.char_iter.pos();
                self.char_iter.skip();
                let end = self.char_iter.pos();

                Some(self.char_iter.create_tok(TokenKind::At, start, end))
            }

            _ => {
                let simple_tok_parse = parse_token_kind!(peek_result);

                if let Some(token_kind) = simple_tok_parse {
                    let start = self.char_iter.pos();
                    self.char_iter.skip();
                    let end = self.char_iter.pos();

                    let tok = self.char_iter.create_tok(token_kind, start, end);

                    Some(tok)
                } else {
                    todo!("Add invalid token diagnostic")
                }
            }
        }
    }
}
