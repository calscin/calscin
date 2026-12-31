//!
//! Declarations about utilities to use Lexer tokens within a higher scope (such as the AST) to quickly write
//! code (such as restrictions that are made on the given Token).
//!

use calsc_diagnostics::{Diagnosed, emit};
use calsc_proc_macros::Diagnostic;
use calsc_span::{SourceMapFileIdx, SpannedSource};
use calsc_utils::str::DisplayJoin;

use super::{Token, TokenKind};

impl<'a> Token<'a> {
    pub fn expect(&self, kind: &TokenKind<'a>, source: SourceMapFileIdx) -> Diagnosed<&Token<'a>> {
        if &self.kind == kind {
            Ok(self)
        } else {
            let span = SpannedSource::new(self.span, source);

            Err(emit!(local ExpectedTokenKindError::Single { choice: kind, got: &self.kind, span }))
        }
    }

    pub fn expect_any(
        &self,
        kinds: &[TokenKind<'a>],
        source: SourceMapFileIdx,
    ) -> Diagnosed<&Token<'a>> {
        if kinds.contains(&self.kind) {
            Ok(self)
        } else {
            let span = SpannedSource::new(self.span, source);

            Err(
                emit!(local ExpectedTokenKindError::Multi { choices: DisplayJoin::from(", ", kinds), got: &self.kind, span }),
            )
        }
    }
}

#[derive(Diagnostic)]
pub(crate) enum ExpectedTokenKindError<'a, 'refs> {
    #[code(id = 1, category(error))]
    #[title = "Expected {choice} got {got}"]
    Single {
        choice: &'refs TokenKind<'a>,
        got: &'refs TokenKind<'a>,

        #[primary_span]
        span: SpannedSource,
    },

    #[code(id = 1, category(error))]
    #[title = "Expected one of {choices} got {got}"]
    Multi {
        choices: DisplayJoin<'refs, TokenKind<'a>>,
        got: &'refs TokenKind<'a>,

        #[primary_span]
        span: SpannedSource,
    },
}
