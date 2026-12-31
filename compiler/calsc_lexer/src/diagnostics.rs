//!
//! Diagnostics emitted by the lexer within the Calscin compiler.
//!

use calsc_proc_macros::Diagnostic;
use calsc_span::Span;
use calsc_utils::str::DisplayJoin;

#[derive(Diagnostic)]
#[code(id = 1, category(error))]
#[title = "Invalid token within the lexer"]
#[message(
    msg = "This happens when the lexer encounters an unexpected character that cannot be a part of a lexer token",
    category(info)
)]
pub(crate) struct InvalidTokenError {
    #[primary_span]
    pub span: Span,
}

#[derive(Diagnostic)]
#[code(id = 1, category(error))]
#[title = "Missing lexer token"]
#[message(msg = "Expected something, got nothing", category(info))]
pub(crate) struct MissingTokenError {
    #[primary_span]
    pub span: Span,
}

#[derive(Diagnostic)]
pub(crate) enum MissingCharError {
    #[code(id = 1, category(error))]
    #[title = "Missing {choice} here"]
    SingleChoice {
        choice: char,

        #[primary_span]
        span: Span,
    },

    #[code(id = 1, category(error))]
    #[title = "Missing a character / symbol here"]
    None {},
}

#[derive(Diagnostic)]
pub(crate) enum ExpectedCharError<'a> {
    #[code(id = 1, category(error))]
    #[title = "Expected {char} got {got}"]
    SingleChoice {
        char: char,
        got: char,

        #[primary_span]
        span: Span,
    },

    #[code(id = 1, category(error))]
    #[title = "Expected one of {choices} got {got}"]
    MultiChoice {
        choices: DisplayJoin<'a, char>,
        got: char,

        #[primary_span]
        span: Span,
    },
}
