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

impl DiagnosticCode {
    pub const fn new_level(code: usize, level: Level) -> DiagnosticCode {
        DiagnosticCode {
            code,
            level_category: Some(level),
        }
    }

    pub const fn new(code: usize) -> DiagnosticCode {
        DiagnosticCode {
            code,
            level_category: None,
        }
    }
}
