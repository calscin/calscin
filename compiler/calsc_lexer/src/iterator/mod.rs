//!
//! Definition for iterators used within the lexer to compute tokens and other token-related elements.
//! The lexer uses iterators to compute tokens since collecting them within structs such as a `Vec` would introduce
//! potentially unneeded overhead.
//!

use calsc_diagnostics::{DiagOutput, Diagnostic, diag};
use calsc_span::{FileLines, SourceMapFileIdx, SpannedSource, file::SourceFile};
use std::{hint::unreachable_unchecked, str::CharIndices};

use crate::{
    diagnostics::InvalidTokenError,
    iterator::char::LexerCharReader,
    parses::{
        comments::parse_comment,
        ident::{can_be_ident_start, parse_identifier},
        num::parse_number,
        parse_text_literal,
    },
    tokens::{Token, TokenKind, parse_token_kind},
    try_create_span,
};

pub mod char;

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
/// use calsc_span::SpanContext;
///
/// let file_contents: String = fs::read_to_string("helloworld.txt").unwrap();
/// let file_chars: CharIndices<'_> = file_contents.char_indices();
///
/// let tok_iterator: LexerTokenIterator<'_> = LexerTokenIterator::new(file_chars);
/// ```
///
///
pub struct LexerTokenIterator<'a> {
    char_it: LexerCharReader<'a>,

    diagnostic_cache: Vec<Diagnostic>,

    file_ctx: &'a mut SourceFile
}

#[repr(transparent)]
pub struct PureTokenIterator<'a> {
    char_it: LexerCharReader<'a>
}

#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
pub struct LexerPos {
    pub ind: u32,
}

impl<'a> LexerTokenIterator<'a> {
    /// Creates a new token iterator using the provided char iterator.
    ///
    /// The token iterator is only valid when the char iterator is in scope.
    ///
    /// # Example
    /// ```no_run
    /// use std::fs;
    /// use std::str::CharIndices;
    /// use calsc_lexer::iterator::{char::LexerCharReader, LexerTokenIterator};
    /// use calsc_span::SpanContext;
    ///
    /// let mut ctx: SpanContext = SpanContext::new();
    /// let fidx = ctx.source_map.append_load("helloworld.txt".into()).unwrap();
    ///
    /// let file_contents: String = fs::read_to_string("helloworld.txt").unwrap();
    /// let file_chars: CharIndices<'_> = file_contents.char_indices();
    ///
    /// let tok_iterator: LexerTokenIterator<'_> = LexerTokenIterator::new(file_chars, fidx);
    /// ```
    ///
    pub fn new(char_it: CharIndices<'a>, file: &'a mut SourceFile, f_idx: SourceMapFileIdx) -> Self {
        Self {
            char_it: LexerCharReader::new(char_it, f_idx),
	    file_ctx: file,
            diagnostic_cache: vec![],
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
    /// use std::fs;
    /// use std::str::CharIndices;
    /// use calsc_lexer::iterator::{char::LexerCharReader, LexerTokenIterator};
    /// use calsc_span::{SpanContext, SourceMapFileIdx};
    /// use calsc_lexer::tokens::{TokenKind, Token};
    ///
    /// let mut iter: LexerTokenIterator<'_> = LexerTokenIterator::new("abc".char_indices(), unsafe { SourceMapFileIdx::from(0) });
    ///
    /// // Reads the next token without incrementing the iterator.
    /// let peeked_tok: Option<Token<'_>> = iter.peek_token_opt();
    ///
    /// assert!(matches!(peeked_tok.unwrap().kind, TokenKind::Ident(_)));
    /// ```
    ///
    pub fn peek_token_opt(&self) -> Option<Token<'a>> {
        let mut cloned = self.replicate();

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
    /// use calsc_span::SourceMapFileIdx;
    ///
    /// let mut iter: LexerTokenIterator<'_> = LexerTokenIterator::new("abc defg".char_indices(), unsafe { SourceMapFileIdx::from(0) });
    ///
    /// // Reads the 5-th token after this one without incrementing the iterator.
    /// let peeked_tok: Option<Token<'_>> = iter.peek_token_opt_n::<1>();
    ///
    /// assert!(matches!(peeked_tok.unwrap().kind, TokenKind::Ident(_)));
    /// ```
    ///
    pub fn peek_token_opt_n<const N: usize>(&self) -> Option<Token<'a>> {
        let mut cloned = self.replicate();

        for _ in 0..N {
            let opt = cloned.next(); // Skip token

            if opt.is_none() {
                return None;
            }
        }

        cloned.next()
    }

    pub fn replicate(&self) -> LexerTokenIterator<'a> {
        Self {
            char_it: self.char_it.clone(),
	    file_ctx
            diagnostic_cache: vec![],
        }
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
            let curr = self.char_it.pos();

            return Some(self.char_it.create_tok(TokenKind::EOF, curr, curr));
        }

        if matches!(peek_result, ' ' | '\n' | '\t') {
            self.char_it.read();
            return self.next();
        }

        // Basic token handling
        if let Some(token_kind) = parse_token_kind!(peek_result) {
            let start = self.char_it.pos();
            self.char_it.skip();
            let end = self.char_it.pos();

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

            match tok {
                Ok(v) => return Some(v),
                Err(DiagOutput::LocalAborted(diag)) | Err(DiagOutput::Delayed(diag)) => {
                    self.diagnostic_cache.push(diag);
                    return self.next();
                }
                Err(DiagOutput::GlobalAborted) => unsafe { unreachable_unchecked() },
            }
        }

        if peek_result == '-' {
            let start = self.char_it.pos();
            self.char_it.skip();
            let end = self.char_it.pos();

            return Some(self.char_it.create_tok(TokenKind::Minus, start, end));
        }

        if peek_result == '\''
            || (peek_result == 'e' && self.char_it.peek_n::<1>().is_some_and(|c| c == '\''))
        {
            let tok = parse_text_literal::<true>(&mut self.char_it);

            match tok {
                Ok(v) => return Some(v),
                Err(DiagOutput::LocalAborted(diag)) | Err(DiagOutput::Delayed(diag)) => {
                    self.diagnostic_cache.push(diag);
                    return self.next();
                }
                Err(DiagOutput::GlobalAborted) => unsafe { unreachable_unchecked() },
            }
        }

        if peek_result == '\"'
            || (peek_result == 'e' && self.char_it.peek_n::<1>().is_some_and(|c| c == '\"'))
        {
            let tok = parse_text_literal::<false>(&mut self.char_it);

            match tok {
                Ok(v) => return Some(v),
                Err(DiagOutput::LocalAborted(diag)) | Err(DiagOutput::Delayed(diag)) => {
                    self.diagnostic_cache.push(diag);
                    return self.next();
                }
                Err(DiagOutput::GlobalAborted) => unsafe { unreachable_unchecked() },
            }
        }

        if can_be_ident_start(peek_result) {
            let tok = parse_identifier(&mut self.char_it);

            match tok {
                Ok(v) => return Some(v),
                Err(DiagOutput::LocalAborted(diag)) | Err(DiagOutput::Delayed(diag)) => {
                    self.diagnostic_cache.push(diag);
                    return self.next();
                }
                Err(DiagOutput::GlobalAborted) => unsafe { unreachable_unchecked() },
            }
        }

        if matches!(peek_result, '/' | '@')
            && self.char_it.peek_n::<1>() == Some('/')
            && matches!(self.char_it.peek_n::<2>(), Some('/') | Some('<'))
        {
            let tok = parse_comment(&mut self.char_it);

            match tok {
                Ok(v) => return Some(v),
                Err(DiagOutput::LocalAborted(diag)) | Err(DiagOutput::Delayed(diag)) => {
                    self.diagnostic_cache.push(diag);
                    return self.next();
                }
                Err(DiagOutput::GlobalAborted) => unsafe { unreachable_unchecked() },
            }
        }

        if peek_result == '/' {
            let start = self.char_it.pos();
            self.char_it.skip();
            let end = self.char_it.pos();

            return Some(self.char_it.create_tok(TokenKind::Slash, start, end));
        }

        if peek_result == '@' {
            let start = self.char_it.pos();
            self.char_it.skip();
            let end = self.char_it.pos();

            return Some(self.char_it.create_tok(TokenKind::At, start, end));
        }

        let span = SpannedSource::new(
            try_create_span(self.char_it.pos().ind, 1).unwrap(),
            self.char_it.f_idx,
        );

        self.diagnostic_cache
            .push(diag!(InvalidTokenError { span }));

        self.next()
    }
}

impl Into<u32> for LexerPos {
    fn into(self) -> u32 {
        self.ind
    }
}

impl Into<usize> for LexerPos {
    fn into(self) -> usize {
        self.ind as usize
    }
}
