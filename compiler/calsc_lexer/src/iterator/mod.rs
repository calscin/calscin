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

/// The iterator for lexer tokens from a [`LexerContext`].
/// This is mainly use to read lexer tokens within the compiler.
///
/// The lifetime `'ctx` represents the lifetime where the *context* exists.
///
/// This iterator is essentially a wrapper of [`PureTokenIterator`] but with context optimizations (such as helping the generation of [`SpannedLine`]).
///
/// Use [`PureTokenIterator`] if you do not have / need a [`LexerContext`].
///
pub struct TokenIterator<'ctx> {
    pure: PureTokenIterator<'ctx>,

    spanned_file_lines: &'ctx mut Vec<SpannedLine>,

    line_start: BytePos,
}

impl<'ctx> TokenIterator<'ctx> {
    #[inline]
    pub fn new(lexer_ctx: &'ctx mut LexerContext<'ctx>) -> TokenIterator<'ctx> {
        let spanned_file = &mut lexer_ctx.span_file;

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
    /// token (valid under lifetime `'ctx`) as an [`Option<Token<'ctx>>`].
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
    /// Check examples from [`PureTokenIterator::peek_token_opt`].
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
