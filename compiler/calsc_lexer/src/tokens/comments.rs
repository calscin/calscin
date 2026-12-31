//!
//! Definitions related to tokens representing comments within the Lexe;r.
//!

use std::fmt::Display;

/// The maximum length of the comment to show within the [`Display`] implementation of a
/// comment token.
pub const COMMENT_DISPLAY_MAX_LEN: usize = 15;

/// Represents the type of the comment token.
///
/// Comments usually have three types:
/// - Top level / global comments (describe comments that document the entire module)
/// - Element comments (describe comments that document a single element, like a struct)
/// - Inlay comments (describe comments that are within code, do not describe anything really)
///
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentType {
    /// A top level / global comment.
    /// Starts with `@//`.
    TopLevel,

    /// An element comment.
    /// Starts with `///`
    Element,

    /// An inlay comment.
    /// Starts with either `//` or `//<` (depending on bounding)
    Inlay(CommentBounds),
}

/// Presence of the bounds within an **inlay** comment.
///
/// Comment bounds are written as `//<` (starting) and `>//` (closing) and allows
/// for some inlay comments to not take the entire line (very neat for inlay comments).
///
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentBounds {
    /// Represents a comment with bounds.
    Bounded,

    /// Represents a comment without bounds.
    Unbounded,
}

/// Represents a comment token's data.
/// This usually includes things like the text content, scope of the comment and whether it was bounded.
#[derive(Debug, Clone)]
pub struct Comment<'contents> {
    /// The text content of the comment.
    /// Spaces are included within it.
    pub content: &'contents str,

    /// The kind of comment the token refers to.
    pub kind: CommentType,
}

impl CommentType {
    /// Checks if the comment is a bounded inlay comment.
    pub fn is_bounded_inlay(&self) -> bool {
        matches!(self, Self::Inlay(CommentBounds::Bounded))
    }

    /// Checks if the comment is an unbounded inlay comment.
    pub fn is_unbounded_inlay(&self) -> bool {
        matches!(self, Self::Inlay(CommentBounds::Unbounded))
    }
}

impl<'contents> PartialEq for Comment<'contents> {
    fn eq(&self, _: &Self) -> bool {
        false // Equality for comments is not supported
    }
}

impl<'contents> Display for Comment<'contents> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let prefix = match self.kind {
            CommentType::TopLevel => "global ",
            CommentType::Element => "element ",
            CommentType::Inlay(CommentBounds::Bounded) => "bounded ",
            CommentType::Inlay(CommentBounds::Unbounded) => "",
        };

        f.write_str(prefix)?;
        f.write_str("comment")?;

        if !self.content.is_empty() {
            f.write_str(": ")?;
        }

        let strip = self.content.trim();
        let stripped = strip.len() >= COMMENT_DISPLAY_MAX_LEN;

        let comment_str = &self.content[..strip.len().min(COMMENT_DISPLAY_MAX_LEN)];

        f.write_str(comment_str)?;

        if stripped {
            f.write_str("...")?;
        }

        Ok(())
    }
}
