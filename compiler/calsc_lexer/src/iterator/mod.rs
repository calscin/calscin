//!
//! Definition for iterators used within the lexer to compute tokens and other token-related elements.
//! The lexer uses iterators to compute tokens since collecting them within structs such as a `Vec` would introduce
//! potentially unneeded overhead.
//!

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
pub struct TokenIterator<'ctx> {
    pure: PureTokenIterator<'ctx>,

    spanned_file_lines: &'ctx mut Vec<SpannedLine>,

    line_start: BytePos,
}

impl<'ctx> TokenIterator<'ctx> {
    #[inline]
    pub fn new(lexer_ctx: &'ctx mut LexerContext<'ctx>) -> TokenIterator<'ctx> {
        let spanned_file = lexer_ctx
            .span_ctx
            .file_map
            .file_mut(lexer_ctx.span_file_idx);

        let spanned_file_contents = &spanned_file.contents.as_str();
        let spanned_file_lines = &mut spanned_file.lines;

        let pure = PureTokenIterator::new(spanned_file_contents.char_indices());

        Self {
            pure,
            spanned_file_lines,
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
    pub fn peek_token_opt(&self) -> Option<Token<'ctx>> {
        let mut cloned = self.pure.clone();

        cloned.next()
    }

    pub fn peek_token_opt_n<const N: usize>(&self) -> Option<Token<'ctx>> {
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

impl<'ctx> Iterator for TokenIterator<'ctx> {
    type Item = Token<'ctx>;

    fn next(&mut self) -> Option<Token<'ctx>> {
        let peek = self.pure.inner().peek();

        // Line-closing encoutered, we update stuff like the span ctx here
        if peek == '\n' || peek == '\0' {
            let len = self.pure.inner().position_bytes() - self.line_start.0;

            let line = SpannedLine::new(self.line_start, len);

            self.spanned_file_lines.push(line);
        }

        self.pure.next()
    }
}
