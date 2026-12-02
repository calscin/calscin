//!
//! Definitions related to diagnostics and anything closely related to them.
//!

#[cfg(feature = "diag_origin_track")]
use crate::diags::origin::DiagnosticOrigin;

use crate::{
    code::{Category, DiagnosticCode, level::Level},
    diags::spans::DiagnosticSpans,
};

pub mod spans;

#[cfg(feature = "diag_origin_track")]
pub mod origin;

/// Represents a diagnostic within the Calscin diagnostic system. Each diagnostic
/// has a code [`DiagnosticCode`] which is composed of a numeric identifier and a [`Level`] (or category).
#[derive(Debug)]
pub struct Diagnostic {
    /// The code of the diagnostic.
    pub code: DiagnosticCode,

    /// The main message / name of the diagnostic.
    pub name: String,

    /// The potential messages of the diagnostic alongside their category
    pub messages: Vec<DiagnosticMessage>,

    /// The container for the Spans related to the diagnostic.
    pub spans: DiagnosticSpans,

    /// The potential *children* of the diagnostics.
    /// Child diagnostics can be used to give more context over the diagnostics.
    pub children: Vec<ChildDiagnostic>,

    /// Optional origin tracking (*within the compiler codebase*) of the creation
    /// of the Diagnostic.
    ///
    /// Gated by `diag_origin_track`
    #[cfg(feature = "diag_origin_track")]
    pub origin: DiagnosticOrigin,
}

/// Represents a message within a Diagnostic.
/// It contains the raw message text and a message category.
/// The category is used for displaying and styling.
#[derive(Debug)]
pub struct DiagnosticMessage(pub String, pub MsgCategory);

/// The category of a [`DiagnosticMessage`].
#[derive(Clone, Debug, PartialEq)]
pub enum MsgCategory {
    /// Represents an info message (gives context)
    Info,

    /// Represents a category bound by a classic [`Level`].
    Level(Level),
}

/// A child diagnostic / subdiagnostic within a real [`Diagnostic`].
///
/// These are usually used to give more context / precision over the actual diagnostic.
///
#[derive(Debug)]
pub struct ChildDiagnostic {
    /// The category of the diagnostic.
    /// This is a diagnostic code category.
    ///
    /// Meaning child diagnostics have the *category part* of an [`DiagnosticCode`] without the
    /// actual code, since children cannot have a code.
    ///
    pub category: Category,

    /// Represents the messages contained within the child diagnostic.
    ///
    /// Similar to [`Diagnostic::messages`].
    pub messages: Vec<DiagnosticMessage>,

    /// Represents the container of Spans related to the child diagnostic.
    ///
    /// Similar to [`Diagnostic::spans`]
    pub spans: DiagnosticSpans,
}

impl Diagnostic {
    /// Creates a new [`Diagnostic`] with the given `code` and `name` (primary message).
    ///
    /// Additionally, this tracks the origin when the feature gate `diag_origin_track` is enabled.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::{Diagnostic, code::DiagnosticCode};
    ///
    /// let diag: Diagnostic = Diagnostic::new(DiagnosticCode::hidden(), "test error!".into());
    /// ```
    ///
    #[inline]
    #[cfg_attr(feature = "diag_origin_track", track_caller)]
    pub fn new(code: DiagnosticCode, name: String) -> Diagnostic {
        Self {
            code,
            name,
            messages: vec![],
            spans: DiagnosticSpans::new(),
            children: vec![],

            #[cfg(feature = "diag_origin_track")]
            origin: DiagnosticOrigin::caller(),
        }
    }
}

impl ChildDiagnostic {
    /// Creates a new [`ChildDiagnostic`] with the given `category` and `messages`.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::code::Category;
    /// use calsc_diagnostics::diags::ChildDiagnostic;
    ///
    /// let child: ChildDiagnostic = ChildDiagnostic::new(Category::Hide, vec![]);
    /// ```
    ///
    #[inline]
    pub const fn new(category: Category, messages: Vec<DiagnosticMessage>) -> ChildDiagnostic {
        Self {
            category,
            messages,
            spans: DiagnosticSpans::new(),
        }
    }
}
