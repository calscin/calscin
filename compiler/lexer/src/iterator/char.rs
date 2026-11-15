use std::str::Chars;

use crate::{
    tokens::{Token, TokenKind},
    utils::PeekableChars,
};

#[derive(Clone)]
pub struct LexerCharReader<'contents, const ESCAPE_CHARS: bool> {
    tracked_pos: usize,
    last_spacing_pos: usize,
    contents: PeekableChars<'contents>,
}

impl<'contents, const ESCAPE_CHARS: bool> LexerCharReader<'contents, ESCAPE_CHARS> {
    pub fn new(chars: Chars<'contents>) -> Self {
        Self {
            tracked_pos: 0,
            last_spacing_pos: 0,
            contents: chars.into(),
        }
    }

    pub fn can_read(&mut self) -> bool {
        self.contents.peek().is_some()
    }

    pub fn can_read_n(&mut self, n: usize) -> bool {
        self.contents.peek_n(n).is_some()
    }

    #[inline]
    pub const fn has_previously_space(&self, ind: usize) -> bool {
        ind != 0 && self.last_spacing_pos == ind - 1
    }

    #[inline]
    pub const fn position(&self) -> usize {
        self.tracked_pos
    }

    pub const unsafe fn set_position(&mut self, pos: usize) {
        self.tracked_pos = pos;
    }

    pub fn read_opt(&mut self) -> Option<char> {
        if !self.can_read() {
            return None;
        }

        let val = unsafe { self.contents.inner.next().unwrap_unchecked() }; // self.can_read checks for readability
        self.tracked_pos += 1;
        self.handle_special_char(val);

        Some(val)
    }

    pub fn read(&mut self) -> char {
        let val = unsafe { self.contents.inner.next().unwrap_unchecked() }; // self.can_read checks for readability
        self.tracked_pos += 1;
        self.handle_special_char(val);

        val
    }

    pub fn skip(&mut self) {
        let _ = self.contents.inner.next();
        self.tracked_pos += 1;
    }

    pub fn skip_n(&mut self, n: usize) {
        for _ in 0..n {
            let _ = self.contents.inner.next();
        }

        self.tracked_pos += n;
    }

    pub fn peek_opt(&mut self) -> Option<char> {
        if !self.can_read() {
            None
        } else {
            let mut inner_iter = self.contents.clone();

            let val = unsafe { inner_iter.inner.next().unwrap_unchecked() }; // self.can_read checks for readability

            if const { ESCAPE_CHARS } {
                let next_char = inner_iter.inner.next();

                if val != '\\' || next_char.is_none() {
                    return Some(val);
                }

                let next_char = unsafe { next_char.unwrap_unchecked() }; // Checked by val != '\\' || next_char.is_none()

                let output = match next_char {
                    '\\' | '\"' | '\'' => next_char,
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    '0' => '\0',
                    _ => {
                        self.skip();
                        return Some(val);
                    }
                };

                self.tracked_pos += 2;
                self.contents = inner_iter;

                Some(output)
            } else {
                Some(val)
            }
        }
    }

    pub fn peek(&mut self) -> char {
        unsafe { self.contents.peek().unwrap_unchecked() } // self.can_read checks for readability
    }

    pub fn peek_n(&mut self, n: usize) -> Option<char> {
        self.contents.peek_n(n)
    }

    pub fn create_tok(&self, kind: TokenKind<'contents>) -> Token<'contents> {
        Token::new(kind, self.has_previously_space(self.tracked_pos))
    }
}

impl<'a, const ESCAPE_CHARS: bool> LexerCharReader<'a, ESCAPE_CHARS> {
    const fn handle_special_char(&mut self, val: char) {
        if matches!(val, ' ' | '\n' | '\t') {
            self.last_spacing_pos = self.tracked_pos;
        }
    }
}
