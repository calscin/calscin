//!
//! Definition for iterators used within the lexer to compute tokens and other token-related elements.
//! The lexer uses iterators to compute tokens since collecting them within structs such as a `Vec` would introduce
//! potentially unneeded overhead.
//!

use calsc_diagnostics::emit;
use calsc_diagnostics::{
    DiagOutput, Diagnosed, Diagnostic,
    emit::{DiagEmitterType, DiagnosticEmitContext, DiagnosticEmitter},
};

use calsc_span::{
    ReadOnlySource, SourceMapFileIdx, SpanContext, SpannedSource,
    file::{SourceFile, SpanLine},
};
use std::hint::unreachable_unchecked;
use std::{io, path::PathBuf};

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
/// as long as the [`CharIndices`] iterator is within scope.
///
/// This iterator can be cheaply cloned and doesn't require any additional heap allocations.
///
/// The token iterator can be constructed with a [`CharIndices`] iterator using the [`LexerTokenIterator::new`] function.
///
/// # Example
///
/// Assuming we want to create the iterator for the contents of the file `helloworld.txt`, such thing can be done as follows:
/// ```no_run
/// use calsc_lexer::iterator::LexerTokenIterator;
/// use calsc_span::SpanContext;
///
/// let mut ctx: SpanContext = SpanContext::new();
///
/// let tok_iterator: LexerTokenIterator<'_> = LexerTokenIterator::from_file(&mut ctx, "helloworld.txt".into())
///     .expect("The file couldn't be read!");
/// ```
///
///
pub struct LexerTokenIterator<'a> {
    pure_inner: PureTokenIterator<'a>,

    file: &'a mut SourceFile,
    f_idx: SourceMapFileIdx,
    emit_type: DiagEmitterType,
}

#[derive(Clone)]
#[repr(transparent)]
pub struct PureTokenIterator<'a> {
    char_it: LexerCharReader<'a>,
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
    /// # Safety
    /// This function uses pointer tricks to allow to have a mutable reference on [`SourceFile`] whilst having an immutable reference
    /// on it's `contents` field. Hence, the safety of this function is only guaranteed if the field isn't modified through the duplicated
    /// `file` mutable reference.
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
    /// let file = ctx.source_map.file_mut(fidx);
    /// let file_chars: CharIndices = file.contents.char_indices();
    ///
    /// let tok_iterator: LexerTokenIterator<'_> = LexerTokenIterator::new(file_chars, &mut file.lines, fidx);
    /// ```
    ///
    pub unsafe fn new(
        file: &'a mut SourceFile,
        f_idx: SourceMapFileIdx,
        emit_type: DiagEmitterType,
    ) -> Self {
        let file_ptr = file as *mut SourceFile;

        Self {
            pure_inner: unsafe {
                PureTokenIterator::new(LexerCharReader::new(
                    file_ptr.as_ref_unchecked().contents.char_indices(),
                    f_idx,
                ))
            },
            file,
            f_idx,
            emit_type,
        }
    }

    /// Loads the file from the `path`, adds it to the given Span context `ctx` and then creates a [`LexerTokenIterator`] for it.
    ///
    /// # Safety
    /// This function uses pointer tricks to allow to have a mutable reference on [`SourceFile`] whilst having an immutable reference
    /// on it's `contents` field. Hence, the safety of this function is only guaranteed if the field isn't modified through the duplicated
    /// `file` mutable reference.
    ///
    pub unsafe fn from_file(
        ctx: &'a mut SpanContext,
        path: PathBuf,
        emit_type: DiagEmitterType,
    ) -> io::Result<LexerTokenIterator<'a>> {
        let fidx = ctx.source_map.append_load(path)?;
        let file = ctx.source_map.file_mut(fidx);

        let file_ptr = file as *mut SourceFile;

        Ok(Self {
            pure_inner: unsafe {
                PureTokenIterator::new(LexerCharReader::new(
                    file_ptr.as_ref_unchecked().contents.char_indices(),
                    fidx,
                ))
            },
            f_idx: fidx,
            file,
            emit_type,
        })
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
    /// ```dont_run
    /// use std::fs;
    /// use std::str::CharIndices;
    /// use calsc_lexer::iterator::{char::LexerCharReader, LexerTokenIterator};
    /// use calsc_span::{SpanContext, SourceMapFileIdx};
    /// use calsc_lexer::tokens::{TokenKind, Token};
    ///
    /// let mut ctx: SpanContext = SpanContext::new();
    /// let mut iter = LexerTokenIterator::from_file(&mut ctx, "helloworld.txt".into())
    ///         .expect("Couldn't load file!");
    ///
    /// // Reads the next token without incrementing the iterator.
    /// let peeked_tok: Token<'_> = iter.peek_token_opt()
    ///         .expect("No tokens to read")
    ///         .expect("Token parsing encountered an error");
    ///
    /// assert!(matches!(peeked_tok.kind, TokenKind::Ident(_)));
    /// ```
    ///
    pub fn peek_token_opt(&self) -> Option<Diagnosed<Token<'a>>> {
        let mut cloned = self.replicate_pure();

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
    /// ```dont_run
    /// use std::str::Chars;
    /// use calsc_lexer::iterator::LexerTokenIterator;
    /// use calsc_lexer::tokens::{Token, TokenKind};
    /// use calsc_span::{SourceMapFileIdx, SpanContext};
    ///
    /// let mut ctx = SpanContext::new();
    /// let mut iter = LexerTokenIterator::from_file(&mut ctx, "helloworld.txt".into())
    ///         .expect("Couldn't load file!");
    ///
    /// // Reads the 5-th token after this one without incrementing the iterator.
    /// let peeked_tok: Option<Token<'_>> = iter.peek_token_opt_n::<1>();
    ///
    /// assert!(matches!(peeked_tok.unwrap().kind, TokenKind::Ident(_)));
    /// ```
    ///
    pub fn peek_token_opt_n<const N: usize>(&self) -> Option<Diagnosed<Token<'a>>> {
        let mut cloned = self.replicate_pure();

        for _ in 0..N {
            let _ = cloned.next()?; // Skip 
        }

        cloned.next()
    }

    pub fn emit(&self, diags: &[Diagnostic]) {
        let emit = self
            .emit_type
            .create(DiagnosticEmitContext::new(ReadOnlySource::File((
                self.f_idx, self.file,
            ))));

        emit.emit(diags);
    }

    /// Copies the given [`LexerTokenIterator`] into a *state-less*, *pure* version [`PureTokenIterator`].
    pub fn replicate_pure(&self) -> PureTokenIterator<'a> {
        self.pure_inner.clone()
    }
}

impl<'a> PureTokenIterator<'a> {
    pub fn new(chars: LexerCharReader<'a>) -> PureTokenIterator<'a> {
        Self { char_it: chars }
    }
}

impl<'a> Iterator for PureTokenIterator<'a> {
    type Item = Diagnosed<Token<'a>>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if !self.char_it.can_read() {
            return None;
        }

        let peek_result = self.char_it.peek();

        if peek_result == '\0' {
            let curr = self.char_it.pos();

            return Some(Ok(self.char_it.create_tok(TokenKind::EOF, curr, curr)));
        }

        if matches!(peek_result, ' ') {
            self.char_it.read();
            return self.next();
        }

        // Basic token handling
        if let Some(token_kind) = parse_token_kind!(peek_result) {
            let start = self.char_it.pos();
            self.char_it.skip();
            let end = self.char_it.pos();

            let tok = self.char_it.create_tok(token_kind, start, end);

            return Some(Ok(tok));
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
            let start = self.char_it.pos();
            self.char_it.skip();
            let end = self.char_it.pos();

            return Some(Ok(self.char_it.create_tok(TokenKind::Minus, start, end)));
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
            let start = self.char_it.pos();
            self.char_it.skip();
            let end = self.char_it.pos();

            return Some(Ok(self.char_it.create_tok(TokenKind::Slash, start, end)));
        }

        if peek_result == '@' {
            let start = self.char_it.pos();
            self.char_it.skip();
            let end = self.char_it.pos();

            return Some(Ok(self.char_it.create_tok(TokenKind::At, start, end)));
        }

        let span = SpannedSource::new(
            try_create_span(self.char_it.pos().ind, 1).unwrap(),
            self.char_it.f_idx,
        );

        Some(Err(emit!(delayed InvalidTokenError { span })))
    }
}

impl<'a> Iterator for LexerTokenIterator<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let pure_result = self.pure_inner.next()?;

        match pure_result {
            Ok(v) if v.kind == TokenKind::NewLine => {
                self.file
                    .lines
                    .append_line(SpanLine::new(self.pure_inner.char_it.pos().ind.into()));

                Some(v)
            }
            Ok(v) => Some(v),

            Err(DiagOutput::PreLocalAbort(diag)) => {
                self.emit(&[*diag]);
                self.next()
            }

            Err(DiagOutput::GlobalUnwindAbort(diag)) => {
                self.emit(&[*diag]);

                // REASON: any emitter should terminate the compilation attempt within
                // itself if it's a global emittion
                unreachable!()
            }

            Err(DiagOutput::PreLocalAbort(diag)) => {
                self.emit(&[*diag]);
                self.next()
            }

            Err(DiagOutput::HandledLocalAbort) => {
                // TODO: check if we could transform this into fancy diagnostic.
                panic!("Already handled diagnostic within lexer! This normally shouldn't happen!")
            }

            Err(DiagOutput::Delayed(_) | DiagOutput::HandledDelayed) => {
                panic!("Usage of soon-to-be removed delayed")
            }
        }
    }
}

impl From<LexerPos> for u32 {
    fn from(value: LexerPos) -> Self {
        value.ind
    }
}

impl From<LexerPos> for usize {
    fn from(value: LexerPos) -> Self {
        value.ind as usize
    }
}
