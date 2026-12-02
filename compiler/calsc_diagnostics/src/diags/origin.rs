//!
//! Conditional origin tracking of the creation of a Diagnostic
//! within the Calscin compiler codebase.
//!
//! Gated by `diag_origin_track`
//!

use core::panic;
use std::borrow::Cow;

/// Represents the origin / location of the emittion
/// of the Diagnostic.
#[derive(Debug)]
pub struct DiagnosticOrigin {
    /// The path to the codebase file.
    pub file: Cow<'static, str>,

    /// The line
    pub line: u32,

    /// The column
    pub col: u32,
}

impl DiagnosticOrigin {
    /// Creates a [`DiagnosticOrigin`] from a [`panic::Location<'static>`].
    #[inline(always)]
    pub fn from_location(loc: &'static panic::Location<'static>) -> DiagnosticOrigin {
        Self {
            file: loc.file().into(),
            line: loc.line(),
            col: loc.column(),
        }
    }

    /// Creates a [`DiagnosticOrigin`] from the caller's origin.
    ///
    /// Make sure to have `#[track_caller]` on your function.
    ///
    #[track_caller]
    pub fn caller() -> DiagnosticOrigin {
        Self::from_location(panic::Location::caller())
    }
}
