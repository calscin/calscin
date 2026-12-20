use calsc_proc_macros::Diagnostic;
use calsc_span::SpannedSource;

use crate::{
    iterator::char::LexerCharReader,
    tokens::{Token, TokenKind, comments::Comment, is_terminating_char},
};

/// Parses a comment within the lexer/
///
/// # Comment Scope
/// Comments can have two scopes: *elements* and *global*.
///
/// Element comments start with `///` and global elements start with `@//`.
///
/// # Comment Bonds
/// You can add bounds to your comment to make it not take the entire line. **They are only available for element comments**
///
/// Bounded comments start with `//<` and end with `>//`, they also cannot be multiple lines (as that wouldn't be clean).
///
pub fn parse_comment<'contents>(reader: &mut LexerCharReader<'contents>) -> Token<'contents> {
    debug_assert!(
        matches!(reader.peek(), '@' | '/'),
        "The comment literal doesn't start with a valid comment start"
    );

    let start_pos = reader.pos();

    let is_global = reader.read() == '@';

    assert_eq!(
        reader.read(),
        '/',
        "Second char of comment opening is invalid"
    );

    let has_bound = reader.read() == '<';
    let mut has_closed_with_bound = false;

    if is_global && has_bound {
        panic!("A global comment cannot have bounds!");
    }

    let cloned_iter = reader.clone().inner_iter();

    let post_opening_comment_start = reader.pos();

    while reader.can_read() {
        let peeked_char = reader.peek();

        if is_terminating_char(peeked_char) {
            break;
        }

        if has_bound
            && peeked_char == '>'
            && reader.peek_n::<1>() == Some('/')
            && reader.peek_n::<2>() == Some('/')
        {
            has_closed_with_bound = true;
            break;
        }

        reader.skip();
    }

    let current_pos: usize = reader.pos().into();
    let post_opening_ind: usize = post_opening_comment_start.into();
    let comment_size: usize = current_pos - post_opening_ind;

    if has_bound {
        reader.skip_n::<3>(); // Skips >//
    }

    if has_bound && !has_closed_with_bound {
        panic!("Using bounds force you to close with one!")
    }

    let raw_str = &cloned_iter.inner.as_str()[..comment_size];

    let comment = Comment {
        content: raw_str,
        is_toplevel_comment: is_global,
        has_bounds: has_bound,
    };

    let end = reader.pos();

    reader.create_tok(TokenKind::Comment(comment), start_pos, end)
}

#[derive(Diagnostic)]
#[code(id = 4, category(error))]
#[title = "A global comment cannot have bounds!"]
pub struct GlobalCommentWBoundsError {
    #[primary_span]
    pub comment_span: SpannedSource,

    #[ctx_span = "Bounds for the comments were introduced here"]
    pub bounds_introduced: SpannedSource
	
}
