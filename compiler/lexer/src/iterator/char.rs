use std::str::Chars;

use crate::{
    tokens::{Token, TokenKind, escape_char_backslash},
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

    pub fn can_read_n<const N: usize>(&mut self) -> bool {
        self.contents.peek_n::<N>().is_some()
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
        let val = self.contents.inner.next()?;
        self.tracked_pos += 1;
        self.handle_special_char(val);

        Some(val)
    }

    #[inline]
    pub fn read(&mut self) -> char {
        unsafe { self.read_opt().unwrap_unchecked() }
    }

    pub fn read_escape_opt(&mut self, escaping: bool) -> Option<char> {
        let mut inner_iter = self.contents.clone();

        let val = inner_iter.inner.next()?;

        if !escaping {
            Some(val)
        } else {
            let next_char = inner_iter.inner.next();

            if val != '\\' || next_char.is_none() {
                self.skip(); // Skips local iter so that `localIter [val] -> [next val]`.
                return Some(val);
            }

            let next_char = unsafe { next_char.unwrap_unchecked() }; // Checked by val != '\\' || next_char.is_none().

            let escaped = escape_char_backslash(next_char);

            if let Some(escaped) = escaped {
                self.tracked_pos += 2;
                Some(escaped)
            } else {
                self.skip();
                Some(val)
            }
        }
    }

    #[inline]
    pub fn read_escape(&mut self, escaping: bool) -> char {
        unsafe { self.read_escape_opt(escaping).unwrap_unchecked() }
    }

    pub fn skip(&mut self) {
        let _ = self.contents.inner.next();
        self.tracked_pos += 1;
    }

    pub fn skip_n<const N: usize>(&mut self) {
        for _ in 0..N {
            let _ = self.contents.inner.next();
        }

        self.tracked_pos += N;
    }

    pub fn peek_opt(&mut self) -> Option<char> {
        self.contents.peek()
    }

    #[inline]
    pub fn peek(&mut self) -> char {
        unsafe { self.peek_opt().unwrap_unchecked() }
    }

    pub fn peek_n<const N: usize>(&mut self) -> Option<char> {
        let mut iter_copy = self.clone();
        iter_copy.skip_n::<N>();

        iter_copy.peek_opt()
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
