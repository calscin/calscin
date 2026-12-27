//!
//! Definitions for the actual lexer and it's usages within the Calscin compiler.
//!

use calsc_span::{SourceMapFileIdx, file::SourceFile};

use crate::iterator::char::LexerCharReader;

pub struct Lexer<'a> {
    pub(crate) char_iter: LexerCharReader<'a>,

    pub(crate) file: &'a SourceFile,
}

impl<'a> Lexer<'a> {
    pub fn new(file: &'a SourceFile, f_idx: SourceMapFileIdx) -> Lexer<'a> {
        Self {
            char_iter: LexerCharReader::new(file.contents.char_indices(), f_idx),
            file,
        }
    }
}
