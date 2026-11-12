use std::str::Chars;

use crate::{
    tokens::{Token, TokenKind},
    utils::PeekableChars,
};

#[derive(Clone)]
pub struct LexerCharReader<'contents> {
    tracked_pos: usize,
    last_spacing_pos: usize,
    contents: PeekableChars<'contents>,
}

impl<'contents> LexerCharReader<'contents> {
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
    }

    pub fn skip_n(&mut self, n: usize) {
        for _ in 0..n {
            let _ = self.contents.inner.next();
        }
    }

    pub fn peek_opt(&mut self) -> Option<char> {
        if !self.can_read() {
            None
        } else {
            let val = unsafe { self.contents.peek().unwrap_unchecked() }; // self.can_read checks for readability

            Some(val)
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

impl<'a> LexerCharReader<'a> {
    const fn handle_special_char(&mut self, val: char) {
        if matches!(val, ' ' | '\n' | '\t') {
            self.last_spacing_pos = self.tracked_pos;
        }
    }
}
