//!
//! Definitions for tokens within the lexer. Tokens represent small pieces of code.
//!

pub mod idents;
pub mod lits;

use crate::macros::token_kinds_ty;
use crate::tokens::idents::Ident;
use crate::tokens::lits::Literal;

#[derive(Debug)]
pub struct Token<'file> {
    pub kind: TokenKind<'file>,

    pub has_space_previously: bool,
}

token_kinds_ty!(
    EOF,

    Literal => [Literal<'file>],
    Ident => [Ident<'file>],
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

impl<'file> Token<'file> {
    pub fn new(kind: TokenKind<'file>, has_space_previously: bool) -> Self {
        Self {
            kind,
            has_space_previously,
        }
    }
}

#[inline]
pub const fn is_terminating_char(char: char) -> bool {
    matches!(char, '\n' | '\0')
}

#[inline]
pub const fn escape_char_backslash(char: char) -> Option<char> {
    match char {
        '\\' | '\"' | '\'' => Some(char),
        'n' => Some('\n'),
        't' => Some('\t'),
        'r' => Some('\r'),
        '0' => Some('\0'),
        _ => None,
    }
}

pub(crate) use parse_token_kind;
