//!
//! Definitions for tokens within the lexer. Tokens represent small pieces of code.
//!

pub mod comments;
pub mod idents;
pub mod lits;

use crate::macros::token_kinds_ty;
use crate::tokens::comments::Comment;
use crate::tokens::idents::Ident;
use crate::tokens::lits::Literal;
use calsc_span::span::Span;

/// A token within the lexer.
///
/// A token contains a kind and additional data for broad kinds.
/// Furthermore, [`Token`] also holds some "context" information about the token's position.
///
/// The lifetime `'file` usually refers to the scope of the file's contents, such as the [`CharIndices`](std::str::CharIndices) scope
/// if using a [`PureTokenIterator`](crate::PureTokenIterator) or the [`LexerContext`](crate::LexerContext) if using a [`TokenIterator`](crate::TokenIterator).
#[derive(Debug)]
pub struct Token<'file> {
    /// The kind of token.
    /// This kind may hold information such as a literal's value or a string's value.
    pub kind: TokenKind<'file>,

    /// The span representing the token.
    pub span: Span,

    pub meta: TokenParsingMetadata,
}

#[derive(Debug, PartialEq, Default)]
pub struct TokenParsingMetadata {
    pub has_previously_space: bool,
}

token_kinds_ty!(
    EOF,

    Literal => [Literal<'file>],
    Ident => [Ident<'file>],
    Comment => [Comment<'file>],

    SemiColon <";"> [';'],
    Dot <"."> ['.'],

    ParenOpen <"("> ['('],
    ParenClose <")"> [')'],
    BraceOpen <"{"> ['{'],
    BraceClose <"}"> ['}'],
    BracketOpen <"["> ['['],
    BracketClose <"]"> [']'],

    At <"@">,
    Pound <"#"> ['#'],
    Tilde <"~"> ['~'],
    Question <"?"> ['?'],
    Colon <":"> [':'],
    Bang <"!"> ['!'],

    AngelBracketOpen <"<"> ['<'],
    AngelBracketClose <">"> ['>'],

    Minus <"-">,
    And <"&"> ['&'],
    Or <"|"> ['|'],
    Plus <"+"> ['+'],
    Star <"*"> ['*'],
    Slash <"/">,
    BackSlash <"\\"> ['\\'],
    Caret <"^"> ['^'],
    Percent <"%"> ['%'],
    Equal <"="> ['='],
);
pub(crate) use parse_token_kind;

impl<'file> Token<'file> {
    /// Creates a new token from the given kind and space information.
    pub fn new(kind: TokenKind<'file>, meta: TokenParsingMetadata, start: u32, size: u32) -> Self {
        let span = Span::new(start, size).expect("Lexer token Span did not fit layout!");

        Self { kind, span, meta }
    }
}

impl TokenParsingMetadata {
    pub fn with_previous_space(mut self, prev: bool) -> TokenParsingMetadata {
        self.has_previously_space = prev;
        self
    }
}

/// Determines if the given `char` is a character that terminates most parsing in the lexer (such as string parsing, number parsing or more).
/// These "terminating" chars being currently the following:
/// - ```\n```
/// - ```\0```
///
/// This function is simple and should generally be inlined.
///
/// # Example
/// ```
/// use calsc_lexer::tokens::is_terminating_char;
///
/// assert!(is_terminating_char('\n'));
/// assert!(is_terminating_char('\0'));
/// assert!(!is_terminating_char('a'));
/// ```
///
#[inline]
pub const fn is_terminating_char(char: char) -> bool {
    matches!(char, '\n' | '\0')
}

/// Attempts to escape the given `char` as if there was a backspace (`\`) before it.
/// This function is used for most of the string escaping within the lexer. If this is a valid
/// "escapable" character, returns a [`Some`] containing the escaped version of the given char, if it isn't escapable, return [`None`].
///
/// # Escaped characters
/// The list of escape characters handled by this function (and thus the lexer) is:
/// - `\`
/// - `\n`
/// - `\t`
/// - `\r`
/// - `\0`
/// - `"`
/// - `'`
///
/// This function is simple and should generally be inlined.
///
/// # Examples
/// ```
/// use calsc_lexer::tokens::escape_char_backslash;
///
/// assert_eq!(escape_char_backslash('\\'), Some('\\'));
/// assert_eq!(escape_char_backslash('n'), Some('\n'));
/// assert_eq!(escape_char_backslash('t'), Some('\t'));
/// assert_eq!(escape_char_backslash('r'), Some('\r'));
/// assert_eq!(escape_char_backslash('0'), Some('\0'));
/// assert_eq!(escape_char_backslash('\"'), Some('\"'));
/// assert_eq!(escape_char_backslash('\''), Some('\''));
/// ```
///
///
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
