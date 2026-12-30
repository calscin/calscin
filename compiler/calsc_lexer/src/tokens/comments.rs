//!
//! Definitions related to tokens representing comments within the Lexe;r.
//!

use std::fmt::Display;

/// The maximum length of the comment to show within the [`Display`] implementation of a
/// comment token.
pub const COMMENT_DISPLAY_MAX_LEN: usize = 15;

/// Represents a comment token's data.
/// This usually includes things like the text content, scope of the comment and whether it was bounded.
#[derive(Debug, Clone)]
pub struct Comment<'contents> {
    /// The text content of the comment.
    /// Spaces are included within it.
    pub content: &'contents str,

    /// Determines if this comment is a top level one (starts with `@//`).
    /// [`true`] if it is a top level comment, [`false`] if it isn't (is thus a local one).
    pub is_toplevel_comment: bool,

    /// Determines if this is a bounded comment (starts with `//<` and ends with `>//`)
    /// A top level comment cannot be bounded right now.
    pub has_bounds: bool,
}

impl<'contents> PartialEq for Comment<'contents> {
    fn eq(&self, _: &Self) -> bool {
        false // Equality for comments is not supported
    }
}

impl<'contents> Display for Comment<'contents> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let prefix = match (self.has_bounds, self.is_toplevel_comment) {
            (true, false) => "bounded ",
            (false, true) => "top-level ",
            (false, false) => "",

            // SAFETY: A toplevel comment cannot be bounded
            (true, true) => unreachable!(),
        };

        f.write_str(prefix)?;
        f.write_str("comment: ")?;

        let strip = self.content.trim();
        let stripped = strip.len() >= COMMENT_DISPLAY_MAX_LEN;

        let comment_str = &self.content[..COMMENT_DISPLAY_MAX_LEN];

        f.write_str(comment_str)?;

        if stripped {
            f.write_str("...")?;
        }

        Ok(())
    }
}
