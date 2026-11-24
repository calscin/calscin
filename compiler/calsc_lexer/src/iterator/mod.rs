//!
//! Definition for iterators used within the lexer to compute tokens and other token-related elements.
//! The lexer uses iterators to compute tokens since collecting them within structs such as a `Vec` would introduce
//! potentially unneeded overhead.
//!

use calsc_errs::{BytePos, file::SpannedLine};

use crate::{LexerContext, tokens::Token};

pub mod char;
pub mod point;
pub mod toks;
pub mod traits;

pub use toks::PureTokenIterator;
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
