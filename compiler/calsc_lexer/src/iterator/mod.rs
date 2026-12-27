//!
//! Definition for iterators used within the lexer to compute tokens and other token-related elements.
//! The lexer uses iterators to compute tokens since collecting them within structs such as a `Vec` would introduce
//! potentially unneeded overhead.
//!

pub mod char;

/// Represents a position within a *lexer*-handled file.
#[derive(Debug, Clone, Copy)]
#[repr(transparent)]
#[deprecated = "might be useless"]
pub struct LexerPos {
    /// The indice of the position
    pub ind: u32,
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
