use calsc_diagnostics::{Diagnosed, emit};
use calsc_proc_macros::Diagnostic;
use calsc_span::Span;
use calsc_utils::str::DisplayJoin;

use crate::{
    diagnostics::ExpectedCharError,
    iterator::char::LexerCharReader,
    tokens::{
        Token, TokenKind,
        comments::{Comment, CommentBounds, CommentType},
        is_terminating_char,
    },
    try_create_span,
};

/// Parses a comment within the lexer/
///
/// # Comment Scope
/// Comments can have three scopes: *inlay*, *element* and *global*.
///
/// Inlay comments start with `//`.
/// Element comments start with `///` and global elements start with `@//`.
///
/// # Comment Bonds
/// You can add bounds to your comment to make it not take the entire line. **They are only available for inlay comments**
///
/// Bounded comments start with `//<` and end with `>//`, they also cannot be multiple lines (as that wouldn't be clean).
///
pub fn parse_comment<'contents>(
    reader: &mut LexerCharReader<'contents>,
) -> Diagnosed<Token<'contents>> {
    debug_assert!(
        matches!(reader.peek(), '@' | '/'),
        "The comment literal doesn't start with a valid comment start"
    );

    let start_pos = reader.pos();

    let is_global = reader.read() == '@';

    if let read = reader.read()
        && read != '/'
    {
        let span = try_create_span(reader.pos().into(), 1, reader.f_idx);

        return Err(emit!(local ExpectedCharError::SingleChoice { char: '/', got: read, span } ));
    }

    // '///'
    //    $
    //  we are here

    let comment_type = match reader.read() {
        '<' if !is_global => CommentType::Inlay(CommentBounds::Bounded),
        '/' if is_global => CommentType::TopLevel,
        '/' => CommentType::Element,
        ' ' => CommentType::Inlay(CommentBounds::Unbounded),

        // Invalid character was found
        c => {
            let span = try_create_span(reader.pos().into(), 1, reader.f_idx);

            let expected_chars = if is_global {
                ['/', ' '].as_slice()
            } else {
                ['/', '<', ' '].as_slice()
            };

            return Err(
                emit!(local ExpectedCharError::MultiChoice { choices: DisplayJoin::from(", ", expected_chars), got: c, span }),
            );
        }
    };

    let mut has_closed_with_bound = false;

    let cloned_iter = reader.clone().inner_iter();

    let post_opening_comment_start = reader.pos();

    while reader.can_read() {
        let peeked_char = reader.peek();

        if is_terminating_char(peeked_char) {
            break;
        }

        if comment_type.is_bounded_inlay()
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

    if has_closed_with_bound {
        reader.skip_n::<3>(); // Skips >//
    }

    let end = reader.pos();

    if comment_type.is_bounded_inlay() && !has_closed_with_bound {
        let span_sz = end.0 - start_pos.0;

        let span = try_create_span(start_pos.into(), span_sz, reader.f_idx);

        return Err(emit!(local NoClosingBoundsWStartBoundError { span }));
    }

    let raw_str = &cloned_iter.inner.as_str()[..comment_size];

    let comment = Comment {
        content: raw_str,
        kind: comment_type,
    };

    Ok(reader.create_tok(TokenKind::Comment(comment), start_pos, end))
}

#[derive(Diagnostic)]
#[code(id = 3, category(error))]
#[title = "A bounded comment must close with bounds!"]
pub struct NoClosingBoundsWStartBoundError {
    #[primary_span]
    pub span: Span,
}
