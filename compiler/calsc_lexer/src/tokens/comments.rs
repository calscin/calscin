//!
//! Definitions related to tokens representing comments within the Lexe;r.
//!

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
