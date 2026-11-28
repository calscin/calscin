//!
//! Definition for iterators used within the lexer to compute tokens and other token-related elements.
//! The lexer uses iterators to compute tokens since collecting them within structs such as a `Vec` would introduce
//! potentially unneeded overhead.
//!

use calsc_span::{
    BytePos,
    file::lines::{FileLines, SpannedLine},
};

use crate::{LexerContext, tokens::Token};

pub mod char;
pub mod point;
pub mod pure;
pub mod traits;

pub use pure::PureTokenIterator;
pub use traits::EscapingCharReader;

pub struct TokenIterator<'tokens, 'ctx> {
    pub pure_iter: PureTokenIterator<'tokens>,

    pub spanned_line_vec: &'ctx mut FileLines,
}

impl<'tokens, 'ctx> TokenIterator<'tokens, 'ctx> {
    pub fn new(ctx: LexerContext<'tokens, 'ctx>) -> TokenIterator<'tokens, 'ctx> {
        Self {
            pure_iter: PureTokenIterator::new(ctx.contents.char_indices()),
            spanned_line_vec: ctx.spanned_line_vec,
        }
    }
}

impl<'tokens, 'ctx> Iterator for TokenIterator<'tokens, 'ctx> {
    type Item = Token<'tokens>;

    fn next(&mut self) -> Option<Token<'tokens>> {
        if self.pure_iter.inner().can_read() {
            let peek = self.pure_iter.inner().peek();

            if peek == '\n' && self.pure_iter.inner().can_read_n::<2>() {
                let line = SpannedLine::new(BytePos(self.pure_iter.inner().position_bytes() + 2));

                self.spanned_line_vec.append_line(line);
            }
        }

        self.pure_iter.next()
    }
}
