use crate::Level;

/// Represents the *error code* of a diagnostic.
#[derive(Clone, Debug, PartialEq)]
pub struct DiagnosticCode {
    /// Represents the numeric code of a diagnostic *ID code*.
    code: usize,

    /// Represents optionally a category of diagnostics it belongs to.
    /// This is a level because they are sorted as levels (eg: `E123`).
    level_category: Option<Level>,
}
