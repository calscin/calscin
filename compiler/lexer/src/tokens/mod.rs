//!
//! Definitions for tokens within the lexer. Tokens represent small pieces of code.
//!

use crate::macros::token_kinds_ty;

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

pub(crate) use parse_token_kind;
