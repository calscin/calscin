//!
//! Definitions for the actual lexer and it's usages within the Calscin compiler.
//!

use calsc_diagnostics::emit;
use calsc_diagnostics::{
    DiagOutput, Diagnosed,
    emit::{DiagEmit, DiagnosticEmitter},
};
use calsc_span::{SourceMapFileIdx, SpannedSource, file::SourceFile};

use crate::{
    diagnostics::InvalidTokenError,
    iterator::char::LexerCharReader,
    parses::{
        comments::parse_comment, ident::parse_identifier, num::parse_number, parse_text_literal,
    },
    tokens::{Token, TokenKind, parse_token_kind},
    try_create_span,
};

#[repr(transparent)]
#[derive(Clone)]
pub struct PureLexer<'a> {
    pub(crate) char_iter: LexerCharReader<'a>,
}

pub struct Lexer<'a> {
    pub(crate) pure_lexer: PureLexer<'a>,

    pub(crate) file: &'a SourceFile,
    pub(crate) emitter: DiagEmit<'a>,
}

impl<'a> Lexer<'a> {
    pub fn new(file: &'a SourceFile, f_idx: SourceMapFileIdx, emitter: DiagEmit<'a>) -> Lexer<'a> {
        Self {
            pure_lexer: PureLexer::new(&file.contents, f_idx),
            file,
            emitter,
        }
    }

    #[inline(always)]
    pub fn peek(&self) -> Option<Diagnosed<Token<'a>>> {
        self.pure_lexer.peek()
    }

    #[inline(always)]
    pub fn peek_n<const N: usize>(&self) -> Option<Diagnosed<Token<'a>>> {
        self.pure_lexer.peek_n::<N>()
    }
}

impl<'a> PureLexer<'a> {
    pub fn new(str: &'a str, f_idx: SourceMapFileIdx) -> PureLexer<'a> {
        Self {
            char_iter: LexerCharReader::new(str.char_indices(), f_idx),
        }
    }

    pub fn peek(&self) -> Option<Diagnosed<Token<'a>>> {
        let mut curr = self.clone();

        curr.next()
    }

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

            ' ' => {
                self.char_iter.read();
                self.next()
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
                    let span = SpannedSource::new(
                        try_create_span(self.char_iter.pos().ind, 1).unwrap(),
                        self.char_iter.f_idx,
                    );

                    Some(Err(emit!(delayed InvalidTokenError { span })))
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
            Ok(v) => Some(v),

            Err(DiagOutput::Delayed(diag) | DiagOutput::LocalAborted(diag)) => {
                self.emitter.emit(&[*diag]);

                let curr = self.pure_lexer.char_iter.pos();

                Some(
                    self.pure_lexer
                        .char_iter
                        .create_tok(TokenKind::Error, curr, curr),
                )
            }

            Err(DiagOutput::GlobalAborted) => unreachable!(),
        }
    }
}
