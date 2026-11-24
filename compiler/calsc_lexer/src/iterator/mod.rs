//!
//! Definition for iterators used within the lexer to compute tokens and other token-related elements.
//! The lexer uses iterators to compute tokens since collecting them within structs such as a `Vec` would introduce
//! potentially unneeded overhead.
//!

use std::str::CharIndices;

use calsc_span::{BytePos, file::SpannedLine};

use crate::{LexerContext, tokens::Token};

pub mod char;
pub mod point;
pub mod pure;
pub mod traits;

pub use pure::PureTokenIterator;
pub use traits::EscapingCharReader;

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
/// use calsc_lexer::TokenIterator;
///
/// let file_contents: String = fs::read_to_string("helloworld.txt").unwrap();
/// let file_chars: CharIndices<'_> = file_contents.char_indices();
///
/// let tok_iterator: TokenIterator<'_> = TokenIterator::new(file_chars);
/// ```
///
pub struct TokenIterator<'contents, 'ctx: 'contents> {
    pure: PureTokenIterator<'contents>,
    lexer_ctx: &'ctx mut LexerContext<'ctx>,

    line_start: BytePos,
}

impl<'contents, 'ctx: 'contents> TokenIterator<'contents, 'ctx> {
    #[inline]
    pub const fn new(
        char_it: CharIndices<'contents>,
        lexer_ctx: &'ctx mut LexerContext<'ctx>,
    ) -> TokenIterator<'contents, 'ctx> {
        let pure = PureTokenIterator::new(char_it);

        Self {
            pure,
            lexer_ctx,
            line_start: BytePos(0),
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
    /// use calsc_span::SpanContext;
    /// use calsc_lexer::{TokenIterator, LexerContext};
    /// use calsc_lexer::tokens::{Token, TokenKind};
    ///
    /// let mut span_ctx: SpanContext = SpanContext::new();
    /// let mut lexer_ctx: LexerContext = LexerContext::new(&mut span_ctx);
    ///
    /// let mut iter: TokenIterator<'_, '_> = TokenIterator::new("abc".char_indices(), &mut lexer_ctx);
    ///
    /// // Reads the next token without incrementing the iterator.
    /// let peeked_tok: Option<Token<'_>> = iter.peek_token_opt();
    ///
    /// assert!(matches!(peeked_tok.unwrap().kind, TokenKind::Ident(_)));
    /// ```
    ///
    #[inline]
    pub fn peek_token_opt(&self) -> Option<Token<'contents>> {
        let mut cloned = self.pure.clone();

        cloned.next()
    }

    pub fn peek_token_opt_n<const N: usize>(&self) -> Option<Token<'contents>> {
        let mut cloned = self.pure.clone();

        for _ in 0..N {
            let opt = cloned.next();

            if opt.is_none() {
                return None;
            }
        }

        cloned.next()
    }
}

impl<'contents, 'ctx: 'contents> Iterator for TokenIterator<'contents, 'ctx> {
    type Item = Token<'contents>;

    fn next(&mut self) -> Option<Token<'contents>> {
        let peek = self.pure.inner().peek();

        // Line-closing encoutered, we update stuff like the span ctx here
        if peek == '\n' || peek == '\0' {
            let file_idx = self.lexer_ctx.span_file_idx;

            let len = self.pure.inner().position_bytes() - self.line_start.0;

            let line = SpannedLine::new(self.line_start, len);

            self.lexer_ctx
                .span_ctx
                .file_map
                .file_mut(file_idx)
                .lines
                .push(line);
        }

        self.pure.next()
    }
}
