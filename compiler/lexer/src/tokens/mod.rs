//!
//! Definitions for tokens within the lexer. Tokens represent small pieces of code.
//!

pub mod lits;

use crate::macros::token_kinds_ty;

#[derive(Debug)]
pub struct Token {
    pub kind: TokenKind,

    pub has_space_previously: bool,
}

token_kinds_ty!(
    EOF,

    Literal,
    Identifier,

    SemiColon <";"> [';'],
    Dot <"."> ['.'],

    ParenOpen <"("> ['('],
    ParenClose <")"> [')'],
    BraceOpen <"{"> ['{'],
    BraceClose <"}"> ['}'],
    BracketOpen <"["> ['['],
    BracketClose <"]"> [']'],

    At <"@"> ['@'],
    Pound <"#"> ['#'],
    Tilde <"~"> ['~'],
    Question <"?"> ['?'],
    Colon <":"> [':'],
    Bang <"!"> ['!'],

    AngelBracketOpen <"<"> ['<'],
    AngelBracketClose <">"> ['>'],

    Minus <"-"> ['-'],
    And <"&"> ['&'],
    Or <"|"> ['|'],
    Plus <"+"> ['+'],
    Star <"*"> ['*'],
    Slash <"/"> ['/'],
    BackSlash <"\\"> ['\\'],
    Caret <"^"> ['^'],
    Percent <"%"> ['%'],
    Equal <"="> ['='],
);

impl Token {
    pub fn new(kind: TokenKind, has_space_previously: bool) -> Self {
        Self {
            kind,
            has_space_previously,
        }
    }
}

pub(crate) use parse_token_kind;
