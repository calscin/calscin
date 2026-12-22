use std::fmt::Display;

use calsc_diagnostics::{Diagnosed, emit};
use calsc_proc_macros::Diagnostic;
use calsc_span::{SourceMapFileIdx, SpannedSource};

use super::{Token, TokenKind};

#[derive(Diagnostic)]
pub enum ExpectedTokenError {
    #[code(id = 1, category(error))]
    #[title = "Expected {option} but got {got}"]
    SingleChoice {
        option: String,
        got: String,

        #[primary_span]
        span: SpannedSource,
    },

    #[code(id = 1, category(error))]
    #[title = "Expected one of {choices} but got {got}"]
    MultiChoice {
        choices: String,
        got: String,

        #[primary_span]
        span: SpannedSource,
    },

    #[code(id = 1, category(error))]
    #[title = "Expected something else than {got}"]
    UnknownChoice {
        got: String,

        #[primary_span]
        span: SpannedSource,
    },
}

#[derive(Diagnostic)]
pub enum ExpectedTokenSpacingError {
    #[code(id = 6, category(error))]
    #[title = "Expected this to be seperated with a space, it isn't"]
    #[message(msg = "Append a space", category(info))]
    ExpectSpaced {
        #[primary_span]
        primary_span: SpannedSource,
    },

    #[code(id = 6, category(error))]
    #[title = "Expected this to be not seperated with a space, it is"]
    #[message(msg = "Remove the space between", category(info))]
    ExpectedUnspaced {
        #[primary_span]
        primary_span: SpannedSource,
    },
}

impl<'file> Token<'file> {
    pub fn expect<'a>(
        &'a self,
        kind_match: &TokenKind<'file>,
        source: SourceMapFileIdx,
    ) -> Diagnosed<&'a Token<'file>> {
        if &self.kind == kind_match {
            Ok(self)
        } else {
            let span = SpannedSource::new(self.span, source);

            Err(
                emit!(delayed ExpectedTokenError::SingleChoice { option: format!("{kind_match}"), got: format!("{}", self.kind), span  }),
            )
        }
    }

    pub fn expect_any<'a>(
        &'a self,
        matches: &[TokenKind<'file>],
        source: SourceMapFileIdx,
    ) -> Diagnosed<&'a Token<'file>> {
        if matches.contains(&self.kind) {
            Ok(self)
        } else {
            let span = SpannedSource::new(self.span, source);

            Err(
                emit!(delayed ExpectedTokenError::new_multi(matches, format!("{}", self.kind), span)),
            )
        }
    }

    pub fn expect_one_display_any<'a>(
        &'a self,
        to_match: &TokenKind<'file>,
        fake_matches: &[TokenKind<'file>],
        source: SourceMapFileIdx,
    ) -> Diagnosed<&'a Token<'file>> {
        if &self.kind == to_match {
            Ok(self)
        } else {
            let span = SpannedSource::new(self.span, source);

            Err(
                emit!(delayed ExpectedTokenError::new_multi(fake_matches, format!("{}", self.kind), span)),
            )
        }
    }

    pub fn expect_spaced<'a>(
        &'a self,
        should_have_prev_space: bool,
        source: SourceMapFileIdx,
    ) -> Diagnosed<&'a Token<'file>> {
        match (self.has_space_previously, should_have_prev_space) {
            (true, true) | (false, false) => Ok(self),
            (false, true) => {
                let span = SpannedSource::new(self.span, source);

                Err(emit!(delayed ExpectedTokenSpacingError::ExpectSpaced {primary_span: span}))
            }
            (true, false) => {
                let span = SpannedSource::new(self.span, source);

                Err(
                    emit!(delayed ExpectedTokenSpacingError::ExpectedUnspaced { primary_span: span }),
                )
            }
        }
    }
}

impl ExpectedTokenError {
    pub fn new_multi<S: Display>(
        choices: &[S],
        got: String,
        span: SpannedSource,
    ) -> ExpectedTokenError {
        let mut choices_str = String::new();

        for (ind, choice) in choices.iter().enumerate() {
            let _ = std::fmt::write(&mut choices_str, format_args!("{choice}"));

            if ind < choices.len() - 1 {
                choices_str.push_str(", ")
            }
        }

        Self::MultiChoice {
            choices: choices_str,
            got,
            span,
        }
    }
}
