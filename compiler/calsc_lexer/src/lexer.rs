//!
//! Definitions for the actual lexer and it's usages within the Calscin compiler.
//!

use calsc_diagnostics::emit;
use calsc_diagnostics::{
    DiagOutput, Diagnosed,
    emit::{DiagEmit, DiagnosticEmitter},
};
use calsc_span::{SourceMapFileIdx, file::SourceFile};
use calsc_utils::str::DisplayJoin;

use crate::diagnostics::MissingTokenError;
use crate::tokens::is_whitespace;
use crate::tokens::utils::ExpectedTokenKindError;
use crate::{
    diagnostics::InvalidTokenError,
    iterator::char::LexerCharReader,
    parses::{
        comments::parse_comment, ident::parse_identifier, num::parse_number, parse_text_literal,
    },
    tokens::{Token, TokenKind, parse_token_kind},
    try_create_span,
};

/// A more *independant* version of the lexer that doesn't emit Diagnostics but instead returns them.
#[repr(transparent)]
#[derive(Clone)]
pub struct PureLexer<'a> {
    pub(crate) char_iter: LexerCharReader<'a>,
}

/// The main and recommended way of using the Lexer.
/// This mainly uses the *Spanning* system of the compiler as the main way of creating a [`Lexer`] struct is by
/// a [`SourceFile`].
///
/// # Behavior with Diagnostics
/// Lexer parsing errors and other diagnostics emitted **by** the lexer (*restriction functions like except do not emit through the lexer*) are directly emitted by the
/// Lexer itself (and the emitter you give it), when a Diagnostic is emitted, the Lexer just outputs a [`Token`] with [`TokenKind::Error`].
///
/// # Usage
/// Using this is trivial, it simply involves creating a [`Lexer`] struct using a [`SourceFile`] and a given emitter and then using the [`Iterator`] implementation
/// to obtain given [`Token`]. Alternatively, you can use *restriction* functions to "except" certain tokens. Note that diagnostics on these exception functions will be
/// **yours** to emit.
///
/// ## Example
/// ```no_run
/// use calsc_lexer::Lexer;
/// use calsc_span::{SpanContext, SourceFile, SourceMapFileIdx};
/// use calsc_diagnostics::emit::DiagEmit;
///
/// let mut ctx: SpanContext = SpanContext::new();
///
/// // Load our file and add it onto the source map
/// let f_idx: SourceMapFileIdx = ctx.source_map.append_load("hello.txt".into())
///     .expect("Couldn't load!");
///
/// // Grab a reference to the file
/// let file: &SourceFile = ctx.source_map.file(f_idx);
///
/// // Create the lexer with the reference
/// let lexer: Lexer<'_> = Lexer::new(file, DiagEmit::debug());
/// ```
///
/// This creates a new [`Lexer`] to look at the contents of the file `"hello.txt"`.
//
pub struct Lexer<'a> {
    pub(crate) pure_lexer: PureLexer<'a>,

    pub(crate) emitter: DiagEmit<'a>,
}

impl<'a> Lexer<'a> {
    /// Creates a new [`Lexer`] on the given [`SourceFile`] file and the given emitter.
    ///
    /// *It is important that the given emitter has access to the [`SourceFile`] with the same index within it, else
    /// it will cause line resolving issues.*
    ///
    /// #Example
    /// ```no_run
    /// use calsc_lexer::Lexer;
    /// use calsc_span::{SpanContext, SourceFile, SourceMapFileIdx};
    /// use calsc_diagnostics::emit::DiagEmit;
    ///
    /// let mut ctx: SpanContext = SpanContext::new();
    ///
    /// // Load our file and add it onto the source map
    /// let f_idx: SourceMapFileIdx = ctx.source_map.append_load("hello.txt".into())
    ///     .expect("Couldn't load!");
    ///
    /// // Grab a reference to the file
    /// let file: &SourceFile = ctx.source_map.file(f_idx);
    ///
    /// // Create the lexer with the reference
    /// let lexer: Lexer<'_> = Lexer::new(file, DiagEmit::debug());
    /// ```
    ///
    /// This creates a new [`Lexer`] to look at the contents of the file `"hello.txt"`.
    ///
    pub fn new(file: &'a SourceFile, emitter: DiagEmit<'a>) -> Lexer<'a> {
        Self {
            pure_lexer: PureLexer::new(&file.contents, file.file_idx),
            emitter,
        }
    }

    /// Looks at the next [`Token`] without incrementing this iterator and
    /// emitting any Diagnostic.
    ///
    /// *This is equivalent to [`PureLexer::peek`].
    ///
    #[inline(always)]
    pub fn peek(&self) -> Option<Diagnosed<Token<'a>>> {
        self.pure_lexer.peek()
    }

    /// Skips `N - 1` tokens and reads the next one (the `N`-th token) without incrementing this iterator
    /// and emitting any Diagnostic.
    ///
    /// *This is equivalent to [`PureLexer::peek_n`].
    ///
    #[inline(always)]
    pub fn peek_n<const N: usize>(&self) -> Option<Diagnosed<Token<'a>>> {
        self.pure_lexer.peek_n::<N>()
    }

    /// Obtains the next token within the [`Lexer`].
    /// Errors if there is none.
    ///
    pub fn next_d(&mut self) -> Diagnosed<Token<'a>> {
        let pos = self.pure_lexer.char_iter.pos();

        match self.next() {
            Some(val) => Ok(val),
            None => Err(
                emit!(local MissingTokenError { span: try_create_span(pos.0, 1, self.pure_lexer.char_iter.f_idx)  } ),
            ),
        }
    }

    /// Obtains the next *meaningful* token within the [`Lexer`] if there's one.
    /// Meaningful tokens are defined within [`TokenKind::is_meaningful`].
    ///
    #[inline]
    pub fn next_meaningful_opt(&mut self) -> Option<Token<'a>> {
        loop {
            let next = self.next()?;

            if !next.kind.is_meaningful() {
                continue;
            }

            return Some(next);
        }
    }

    /// Obtains the next *meaningful* token within the [`Lexer`].
    /// Errors if there is none.
    ///
    #[inline]
    pub fn next_meaningful(&mut self) -> Diagnosed<Token<'a>> {
        let pos = self.pure_lexer.char_iter.pos();

        let next = self.peek();
        let next_meaningful = self.next_meaningful_opt();

        match (next, next_meaningful) {
            (_, Some(tok)) => Ok(tok),
            (Some(Ok(tok)), None) => Err(
                emit!(local ExpectedTokenKindError::InvertedMulti { invalids: DisplayJoin::from(", ", TokenKind::NON_MEANINGFUL_TOKENS.as_slice()), got: &tok.kind, span: tok.span }),
            ),
            // Here next_meaningful_opt would already emit lexer parsing diagnostics.
            (Some(Err(_)), None) | (None, None) => Err(
                emit!(local MissingTokenError {  span: try_create_span(pos.0, 1, self.pure_lexer.char_iter.f_idx) }),
            ),
        }
    }

    /// Obtains the next *meaningful* token within the [`Lexer`] if there's one without incrementing the iterator.
    /// Meaningful tokens are defind within [`TokenKind::is_meaningful`].
    ///
    pub fn peek_meaningful(&self) -> Option<Diagnosed<Token<'a>>> {
        let mut peek_clone = self.pure_lexer.clone();

        loop {
            let next = match peek_clone.next()? {
                Ok(v) => v,
                Err(err) => return Some(Err(err)),
            };

            if !next.kind.is_meaningful() {
                continue;
            }

            return Some(Ok(next));
        }
    }
}

impl<'a> PureLexer<'a> {
    /// Creates a new [`PureLexer`] based on the given contents and the file index `f_idx`.
    ///
    /// *Naturally, the `f_idx` must refer to the actual file, hence why it is recommended to simply use [`Lexer`] instead*.
    ///
    pub fn new(str: &'a str, f_idx: SourceMapFileIdx) -> PureLexer<'a> {
        Self {
            char_iter: LexerCharReader::new(str.char_indices(), f_idx),
        }
    }

    /// Looks at the next [`Token`] without incrementing this iterator and
    /// emitting any Diagnostic.
    pub fn peek(&self) -> Option<Diagnosed<Token<'a>>> {
        let mut curr = self.clone();

        curr.next()
    }

    /// Skips `N - 1` tokens and reads the next one (the `N`-th token) without incrementing this iterator
    /// and emitting any Diagnostic.
    pub fn peek_n<const N: usize>(&self) -> Option<Diagnosed<Token<'a>>> {
        let mut curr = self.clone();

        for _ in 0..N {
            // We do not allow peeking to go beyond errored tokens
            if curr.next()?.is_err() {
                return None;
            }
        }

        curr.next()
    }
}

impl<'a> Iterator for PureLexer<'a> {
    type Item = Diagnosed<Token<'a>>;

    fn next(&mut self) -> Option<Diagnosed<Token<'a>>> {
        if !self.char_iter.can_read() {
            return None;
        }

        let peek_result = self.char_iter.peek();

        match peek_result {
            '\0' => {
                let curr = self.char_iter.pos();
                Some(Ok(self.char_iter.create_tok(TokenKind::EOF, curr, curr)))
            }

            c if is_whitespace(c) => {
                let start = self.char_iter.pos();

                self.char_iter.skip();

                // Peeks onto the next whitespaces to make only one whitespace token per whitespace "group"
                while let Some(peek_char) = self.char_iter.peek_opt()
                    && is_whitespace(peek_char)
                {
                    self.char_iter.skip();
                }

                let end = self.char_iter.pos();

                let tok = self.char_iter.create_tok(TokenKind::Whitespace, start, end);

                Some(Ok(tok))
            }

            '0'..='9' | '-'
                if peek_result != '-'
                    || self
                        .char_iter
                        .peek_n::<1>()
                        .is_some_and(|i| i.is_ascii_digit()) =>
            {
                let tok = parse_number(&mut self.char_iter);

                Some(tok)
            }

            '-' => {
                let start = self.char_iter.pos();
                self.char_iter.skip();
                let end = self.char_iter.pos();

                Some(Ok(self.char_iter.create_tok(TokenKind::Minus, start, end)))
            }

            '\'' => {
                let tok = parse_text_literal::<true>(&mut self.char_iter);

                Some(tok)
            }

            '\"' => {
                let tok = parse_text_literal::<false>(&mut self.char_iter);

                Some(tok)
            }

            'e' if self.char_iter.peek_n::<1>() == Some('\'') => {
                let tok = parse_text_literal::<true>(&mut self.char_iter);

                Some(tok)
            }

            'e' if self.char_iter.peek_n::<1>() == Some('\"') => {
                let tok = parse_text_literal::<false>(&mut self.char_iter);

                Some(tok)
            }

            // Ident
            '_' | 'a'..='z' | 'A'..='Z' => {
                let tok = parse_identifier(&mut self.char_iter);

                Some(tok)
            }

            '/' | '@'
                if self.char_iter.peek_n::<1>() == Some('/')
                    && matches!(self.char_iter.peek_n::<2>(), Some('/') | Some('<')) =>
            {
                let tok = parse_comment(&mut self.char_iter);

                Some(tok)
            }

            '/' => {
                let start = self.char_iter.pos();
                self.char_iter.skip();
                let end = self.char_iter.pos();

                Some(Ok(self.char_iter.create_tok(TokenKind::Slash, start, end)))
            }

            '@' => {
                let start = self.char_iter.pos();
                self.char_iter.skip();
                let end = self.char_iter.pos();

                Some(Ok(self.char_iter.create_tok(TokenKind::At, start, end)))
            }

            _ => {
                let simple_tok_parse = parse_token_kind!(peek_result);

                if let Some(token_kind) = simple_tok_parse {
                    let start = self.char_iter.pos();
                    self.char_iter.skip();
                    let end = self.char_iter.pos();

                    let tok = self.char_iter.create_tok(token_kind, start, end);

                    Some(Ok(tok))
                } else {
                    let span =
                        try_create_span(self.char_iter.pos().into(), 1, self.char_iter.f_idx);

                    Some(Err(emit!(local InvalidTokenError { span })))
                }
            }
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        let next = self.pure_lexer.next()?;

        match next {
            Ok(v) => return Some(v),

            Err(DiagOutput::PreLocalAbort(diag)) => {
                self.emitter.emit(&diag);
            }

            Err(DiagOutput::HandledLocalAbort) => {}

            Err(DiagOutput::GlobalUnwindAbort(diag)) => {
                self.emitter.emit(&diag);
                unreachable!() // Unreachable because emitter is supposed to exit the program
            }
        }

        let curr = self.pure_lexer.char_iter.pos();

        Some(
            self.pure_lexer
                .char_iter
                .create_tok(TokenKind::Error, curr, curr),
        )
    }
}
