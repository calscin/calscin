use std::fmt::Display;

use crate::Level;

/// Represents the *error code* of a diagnostic.
#[derive(Clone, Debug, PartialEq)]
pub struct DiagnosticCode {
    /// Represents the numeric code of a diagnostic *ID code*.
    pub(crate) code: usize,

    /// Represents optionally a category of diagnostics it belongs to.
    /// This is a level because they are sorted as levels (eg: `E123`).
    pub(crate) level_category: Option<Level>,
}

impl Display for DiagnosticCode {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.level_category.is_none() {
            return write!(f, "{}", self.code);
        }

        write!(
            f,
            "{}{}",
            self.level_category.as_ref().unwrap().code_prefix(),
            self.code
        )
    }
}
