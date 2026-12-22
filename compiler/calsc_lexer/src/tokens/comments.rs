use std::fmt::{Display, Formatter, Result as FmtResult};

pub(crate) const COMMENT_DISPLAY_FMT_STRIP_LEN: usize = 10;

/// Represents a comment token's data.
/// This usually includes things like the text content, scope of the comment and whether it was bounded.
#[derive(Debug, Clone)]
pub struct Comment<'contents> {
    pub content: &'contents str,
    pub is_toplevel_comment: bool,
    pub has_bounds: bool,
}

impl<'contents> PartialEq for Comment<'contents> {
    fn eq(&self, _: &Self) -> bool {
        false // Equality for comments is not supported
    }
}

impl<'contents> Display for Comment<'contents> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        if self.is_toplevel_comment {
            f.write_str("top-level ")?;
        }

        if self.has_bounds {
            f.write_str("bounded ")?;
        }

        f.write_str("comment literal: ")?;

        let stripped_comment_val =
            &self.content[..self.content.len().min(COMMENT_DISPLAY_FMT_STRIP_LEN)];
        let stripped_triple_dots = if self.content.len() > COMMENT_DISPLAY_FMT_STRIP_LEN {
            "..."
        } else {
            ""
        };

        f.write_str(stripped_comment_val)?;
        f.write_str(stripped_triple_dots)
    }
}
