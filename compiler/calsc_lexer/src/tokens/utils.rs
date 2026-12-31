//!
//! Declarations about utilities to use Lexer tokens within a higher scope (such as the AST) to quickly write
//! code (such as restrictions that are made on the given Token).
//!

use calsc_diagnostics::{Diagnosed, emit};
use calsc_proc_macros::Diagnostic;
use calsc_span::Span;
use calsc_utils::str::DisplayJoin;

use super::{Token, TokenKind};

impl<'a> Token<'a> {
    /// Expects the token to be of a given [`TokenKind`] `kind`.
    ///
    /// # Returns
    /// Returns [`Ok`] containing a reference to the token if the kinds match.
    /// Returns [`Diagnosed::Err`] if it doesn't match.
    ///
    pub fn expect(&self, kind: &TokenKind<'a>) -> Diagnosed<&Token<'a>> {
        if &self.kind == kind {
            Ok(self)
        } else {
            Err(
                emit!(local ExpectedTokenKindError::Single { choice: kind, got: &self.kind, span: self.span }),
            )
        }
    }

    /// Expects the kind of the token to be any of the provided [`TokenKind`] `kinds`.
    ///
    /// # Returns
    /// Returns [`Ok`] containing a reference to the token if the token is of one of the kinds.
    /// Returns [`Diagnosed::Err`] if it doesn't match.
    ///
    pub fn expect_any(&self, kinds: &[TokenKind<'a>]) -> Diagnosed<&Token<'a>> {
        if kinds.contains(&self.kind) {
            Ok(self)
        } else {
            Err(
                emit!(local ExpectedTokenKindError::Multi { choices: DisplayJoin::from(", ", kinds), got: &self.kind, span: self.span }),
            )
        }
    }

    /// Behaves like [`Self::expect`] (on `kind`) but displays a Diagnostic like [`Self::expect_any`] (on `display`).
    /// This is sometimes used when already manually checking for some entries.
    ///
    /// # Returns
    /// Returns [`Ok`] containing a reference to the token if the kinds match.
    /// Returns [`Diagnosed::Err`] if it doesn't match. Displays like a [`Self::expect_any`] diagnostic.
    ///
    pub fn expect_one_display_any(
        &self,
        kind: &TokenKind<'a>,
        display: &[TokenKind<'a>],
    ) -> Diagnosed<&Token<'a>> {
        if &self.kind == kind {
            Ok(self)
        } else {
            Err(
                emit!(local ExpectedTokenKindError::Multi { choices: DisplayJoin::from(", ", display), got: &self.kind, span: self.span }),
            )
        }
    }

    /// Enforces the presence of a space before the token (or not).
    /// Enforcing that the presence of a space before the token matches `spaces_before`.
    ///
    /// # Returns
    /// Returns [`Ok`] containing a reference to the token if the spacing presence is the same as the expected state.
    /// Returns [`Diagnosed::Err`] if it doesn't match.
    ///
    pub fn expected_spacing(&self, spaces_before: bool) -> Diagnosed<&Token<'a>> {
        if self.has_space_previously == spaces_before {
            Ok(self)
        } else {
            if spaces_before {
                Err(emit!(local ExpectedSpacingModeError::ExpectedSpaced { span: self.span }))
            } else {
                Err(emit!(local ExpectedSpacingModeError::ExpectedGlued { span: self.span }))
            }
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
        span: Span,
    },

    #[code(id = 1, category(error))]
    #[title = "Expected one of {choices} got {got}"]
    Multi {
        choices: DisplayJoin<'refs, TokenKind<'a>>,
        got: &'refs TokenKind<'a>,

        #[primary_span]
        span: Span,
    },

    #[code(id = 1, category(error))]
    #[title = "Expected none of {invalids} but got {got}"]
    InvertedMulti {
        invalids: DisplayJoin<'refs, TokenKind<'a>>,
        got: &'refs TokenKind<'a>,

        #[primary_span]
        span: Span,
    },
}

#[derive(Diagnostic)]
pub(crate) enum ExpectedSpacingModeError {
    #[code(id = 2, category(error))]
    #[title = "Expected spaces before this"]
    ExpectedSpaced {
        #[primary_span]
        span: Span,
    },

    #[code(id = 2, category(error))]
    #[title = "Expected no spaces before this"]
    ExpectedGlued {
        #[primary_span]
        span: Span,
    },
}
