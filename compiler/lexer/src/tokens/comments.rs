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
