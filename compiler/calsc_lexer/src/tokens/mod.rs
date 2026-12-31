//!
//! Definitions for tokens within the lexer. Tokens represent small pieces of code.
//!

pub mod comments;
pub mod idents;
pub mod lits;
pub mod utils;

use calsc_span::Span;

use crate::macros::token_kinds_ty;
use crate::tokens::comments::Comment;
use crate::tokens::idents::Ident;
use crate::tokens::lits::Literal;

/// A token within the lexer.
///
/// A token contains a kind and additional data for broad kinds.
/// Furthermore, [`Token`] also holds some "context" information about the token's position.
///
/// The lifetime `'file` usually refers to the lifetime of the file within the [`SpanContext`](calsc_span::SpanContext) given by
/// the [`Lexer`](crate::Lexer) (or [`PureLexer`](crate::PureLexer)).
///
#[derive(Debug)]
pub struct Token<'file> {
    /// The kind of token.
    /// This kind may hold information such as a literal's value or a string's value.
    pub kind: TokenKind<'file>,

    /// Determines if this token had a space before it's start.
    /// Used mostly for parsing purposes.
    pub has_space_previously: bool,

    /// The span of the token.
    /// Represents the position and size of the token alongside some other metadata.
    pub span: Span,
}

token_kinds_ty!(
    EOF <"End of File">,
    Error <"???">,

    NewLine <"\\n"> ['\n'],
    Tab <"\\t"> ['\t'],

    Literal => [Literal<'file>] (val),
    Ident => [Ident<'file>] (val),
    Comment => [Comment<'file>] (val),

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

impl<'file> Token<'file> {
    /// Creates a new token from the given kind and space information.
    pub fn new(kind: TokenKind<'file>, span: Span, has_space_previously: bool) -> Self {
        Self {
            kind,
            span,
            has_space_previously,
        }
    }
}

impl<'file> TokenKind<'file> {
    /// Checks if the [`TokenKind`] is categorized as being *spacing sugar*.
    /// `strictly_same_line` determines if the sugar should be forced to stay within **the current line**.
    ///
    /// The following kinds are spacing sugar:
    /// - Tabs `\t`
    /// - Newlines `\n` (only when `strictly_same_line` is false)
    ///
    /// *Spaces themselves aren't tokens and thus do not need to be there*
    ///
    /// Kinds that are marked as *spacing sugar* are naturally skipped within some parsing functions,
    /// allowing for both of these to parse the same on some parsers:
    /// ```text
    /// a       b       c // First
    /// abc // Second
    /// ```
    ///
    pub fn is_spacing_sugar(&self, strictly_same_line: bool) -> bool {
        matches!(self, Self::Tab) || strictly_same_line && matches!(self, Self::NewLine)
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
