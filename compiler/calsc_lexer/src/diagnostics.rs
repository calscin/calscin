//!
//! Diagnostics emitted by the lexer within the Calscin compiler.
//!

use calsc_proc_macros::Diagnostic;
use calsc_span::SpannedSource;

#[derive(Diagnostic)]
#[code(id = 1, category(error))]
#[title = "Invalid token within the lexer"]
#[message(
    msg = "This happens when the lexer encounters an unexpected character that cannot be a part of a lexer token",
    category(info)
)]
pub struct InvalidTokenError {
    #[primary_span]
    pub span: SpannedSource,
}

#[derive(Diagnostic)]
pub enum MissingCharError {
    #[code(id = 1, category(error))]
    #[title = "Missing {choice} here"]
    SingleChoice {
        choice: char,

        #[primary_span]
        span: SpannedSource,
    },

    #[code(id = 1, category(error))]
    #[title = "Missing one of {choices}"]
    MultiChoice {
        choices: String,

        #[primary_span]
        span: SpannedSource,
    },

    #[code(id = 1, category(error))]
    #[title = "Missing a character / symbol here"]
    None {},
}

#[derive(Diagnostic)]
pub enum ExpectedCharError {
    #[code(id = 1, category(error))]
    #[title = "Expected {char} got {got}"]
    SingleChoice {
        char: char,
        got: char,

        #[primary_span]
        span: SpannedSource,
    },

    #[code(id = 1, category(error))]
    #[title = "Expected one of {choices} but got {got}"]
    MultiChoice {
        got: char,
        choices: String,

        #[primary_span]
        span: SpannedSource,
    },

    #[code(id = 1, category(error))]
    #[title = "Expected something, got {got}"]
    UnknownChoice {
        got: char,
        #[primary_span]
        span: SpannedSource,
    },
}

impl ExpectedCharError {
    pub fn multichoice(span: SpannedSource, got: char, choices: &[&'static str]) -> Self {
        Self::MultiChoice {
            got,
            choices: choices.join(", "),
            span,
        }
    }
}
