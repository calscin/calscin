//!
//! Definitions related to diagnostic themselves, their creation and more.
//!

mod code;
pub use code::*;

pub mod span;

use crate::Level;

pub trait Diagnostic {
    /// The diagnostic level emitted by such diagnostic.
    const EMITTED_LEVEL: Level;

    /// The optional *error code* of the diagnostic.
    const CODE: Option<DiagnosticCode>;
}
