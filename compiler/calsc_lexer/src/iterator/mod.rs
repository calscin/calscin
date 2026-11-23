//!
//! Definition for iterators used within the lexer to compute tokens and other token-related elements.
//! The lexer uses iterators to compute tokens since collecting them within structs such as a `Vec` would introduce
//! potentially unneeded overhead.
//!

use std::str::CharIndices;

use calsc_errs::file::SpannedFile;

use crate::{
    iterator::char::LexerCharReader,
    parses::{
        comments::parse_comment,
        ident::{can_be_ident_start, parse_identifier},
        num::parse_number,
        parse_text_literal,
    },
    tokens::{Token, TokenKind, parse_token_kind},
};

pub mod char;
pub mod point;

/// The iterator for lexer tokens. Mainly used to compute [`Token`] from the given char iterator.
///
/// The lifetime `'contents` represents the validity of the char iterator. Thus, the token iterator can only be used
/// as long as the [`Chars`] iterator is within scope.
///
/// This iterator can be cheaply cloned and doesn't require any additional heap allocations.
///
/// The token iterator can be constructed with a [`Chars`] iterator using the [`LexerTokenIterator::new`] function.
///
/// # Example
///
/// Assuming we want to create the iterator for the contents of the file `helloworld.txt`, such thing can be done as follows:
/// ```no_run
/// use std::fs;
/// use std::str::CharIndices;
/// use calsc_lexer::iterator::LexerTokenIterator;
///
/// let file_contents: String = fs::read_to_string("helloworld.txt").unwrap();
/// let file_chars: CharIndices<'_> = file_contents.char_indices();
///
/// let tok_iterator: LexerTokenIterator<'_> = LexerTokenIterator::new(file_chars);
/// ```
///
///
#[derive(Clone)]
#[repr(transparent)]
pub struct LexerTokenIterator<'contents> {
    char_it: LexerCharReader<'contents>,
}

impl<'contents> LexerTokenIterator<'contents> {
    /// Creates a new token iterator using the provided char iterator.
    ///
    /// The token iterator is only valid when the char iterator is in scope.
    ///
    /// # Example
    /// ```no_run
    /// use std::fs;
    /// use std::str::CharIndices;
    /// use calsc_lexer::iterator::LexerTokenIterator;
    ///
    /// let file_contents: String = fs::read_to_string("helloworld.txt").unwrap();
    /// let file_chars: CharIndices<'_> = file_contents.char_indices();
    ///
    /// let tok_iterator: LexerTokenIterator<'_> = LexerTokenIterator::new(file_chars);
    /// ```
    ///
    pub const fn new(char_it: CharIndices<'contents>) -> Self {
        Self {
            char_it: LexerCharReader::new(char_it, None),
        }
    }

    pub const fn new_filed(file: &'contents mut SpannedFile) -> Self {
        Self {
            char_it: LexerCharReader::new(file.contents.char_indices(), Some(file)),
        }
    }

    /// Reads the next token without incrementing the iterator, conditionally returning the
    /// token (valid under lifetime `'contents`) as an [`Option<Token<'contents>>`].
    ///
    /// <div class="warning">
    /// This function clones the iterator in order to peek.
    /// </div>
    ///
    /// # Returns
    /// - [`None`]: There are no tokens left to read (within the char iterator).
    /// - [`Some`]: The next token was successfully read.
    ///
    /// # Example
    /// ```
    /// use std::str::Chars;
    /// use calsc_lexer::iterator::LexerTokenIterator;
    /// use calsc_lexer::tokens::{Token, TokenKind};
    ///
    /// let mut iter: LexerTokenIterator<'_> = LexerTokenIterator::new("abc".char_indices());
    ///
    /// // Reads the next token without incrementing the iterator.
    /// let peeked_tok: Option<Token<'_>> = iter.peek_token_opt();
    ///
    /// assert!(matches!(peeked_tok.unwrap().kind, TokenKind::Ident(_)));
    /// ```
    ///
    pub fn peek_token_opt(&self) -> Option<Token<'contents>> {
        let mut cloned = self.clone();

        cloned.next()
    }

    /// Reads the `N`-th token after the current one without incrementing the iterator, conditionally returning the
    /// token (valid under lifetime `'contents`) as an [`Option<Token<'contents>>`].
    ///
    /// <div class="warning">
    /// This function clones the iterator in order to peek.
    /// </div>
    ///
    /// # Const Params
    /// - `N`: The amount of tokens to "skip" before reading.
    ///
    /// # Returns
    /// - [`None`]: There are no tokens left to read (within the char iterator).
    /// - [`Some`]: The next token was successfully read.
    ///
    /// # Example
    /// ```
    /// use std::str::Chars;
    /// use calsc_lexer::iterator::LexerTokenIterator;
    /// use calsc_lexer::tokens::{Token, TokenKind};
    ///
    /// let mut iter: LexerTokenIterator<'_> = LexerTokenIterator::new("abc defg".char_indices());
    ///
    /// // Reads the 5-th token after this one without incrementing the iterator.
    /// let peeked_tok: Option<Token<'_>> = iter.peek_token_opt_n::<1>();
    ///
    /// assert!(matches!(peeked_tok.unwrap().kind, TokenKind::Ident(_)));
    /// ```
    ///
    pub fn peek_token_opt_n<const N: usize>(&self) -> Option<Token<'contents>> {
        let mut cloned = self.clone();

        for _ in 0..N {
            let opt = cloned.next(); // Skip token

            if opt.is_none() {
                return None;
            }
        }

        cloned.next()
    }
}

impl<'contents> Iterator for LexerTokenIterator<'contents> {
    type Item = Token<'contents>;

    #[inline]
    fn next(&mut self) -> Option<Token<'contents>> {
        if !self.char_it.can_read() {
            return None;
        }

        let peek_result = self.char_it.peek();

        if peek_result == '\0' {
            self.char_it.handle_line_end();

            let point = self.char_it.position();

            return Some(
                self.char_it
                    .create_tok(TokenKind::EOF, point.clone(), point),
            );
        }

        if matches!(peek_result, '\n') {
            self.char_it.handle_line_end();
            self.char_it.read();

            return self.next();
        }

        if matches!(peek_result, ' ' | '\t') {
            self.char_it.read();

            return self.next();
        }

        // Basic token handling
        if let Some(token_kind) = parse_token_kind!(peek_result) {
            let start = self.char_it.position();
            self.char_it.skip();
            let end = self.char_it.position();

            let tok = self.char_it.create_tok(token_kind, start, end);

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

        if peek_result == '-' {
            let start = self.char_it.position();
            self.char_it.skip();
            let end = self.char_it.position();

            return Some(self.char_it.create_tok(TokenKind::Minus, start, end));
        }

        if peek_result == '\''
            || (peek_result == 'e' && self.char_it.peek_n::<1>().is_some_and(|c| c == '\''))
        {
            let tok = parse_text_literal::<true>(&mut self.char_it);

            return Some(tok);
        }

        if peek_result == '\"'
            || (peek_result == 'e' && self.char_it.peek_n::<1>().is_some_and(|c| c == '\"'))
        {
            let tok = parse_text_literal::<false>(&mut self.char_it);

            return Some(tok);
        }

        if can_be_ident_start(peek_result) {
            let tok = parse_identifier(&mut self.char_it);

            return Some(tok);
        }

        if matches!(peek_result, '/' | '@')
            && self.char_it.peek_n::<1>() == Some('/')
            && matches!(self.char_it.peek_n::<2>(), Some('/') | Some('<'))
        {
            let tok = parse_comment(&mut self.char_it);

            return Some(tok);
        }

        if peek_result == '/' {
            let start = self.char_it.position();
            self.char_it.skip();
            let end = self.char_it.position();

            return Some(self.char_it.create_tok(TokenKind::Slash, start, end));
        }

        if peek_result == '@' {
            let start = self.char_it.position();
            self.char_it.skip();
            let end = self.char_it.position();

            return Some(self.char_it.create_tok(TokenKind::At, start, end));
        }

        panic!("Invalid token!")
    }
}
