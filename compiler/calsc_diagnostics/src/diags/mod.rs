//!
//! Definitions related to diagnostics and anything closely related to them.
//!

use calsc_span::SpannedSource;

#[cfg(feature = "diag_origin_track")]
use crate::diags::origin::DiagnosticOrigin;

use crate::{
    Category,
    code::DiagnosticCode,
    diags::spans::{DiagnosticSpans, SpanWithLabel},
};

pub mod spans;

#[cfg(feature = "diag_origin_track")]
pub mod origin;

/// Represents a diagnostic within the Calscin diagnostic system. Each diagnostic
/// has a code [`DiagnosticCode`] which is composed of a numeric identifier and a [`Level`](crate::Level) (or category).
#[derive(Debug)]
pub struct Diagnostic {
    /// The code of the diagnostic.
    pub code: DiagnosticCode,

    pub forced_abort: bool,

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
pub struct DiagnosticMessage(pub String, pub Category);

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
            forced_abort: false,
            messages: vec![],
            spans: DiagnosticSpans::new(),
            children: vec![],

            #[cfg(feature = "diag_origin_track")]
            origin: DiagnosticOrigin::caller(),
        }
    }

    pub fn message(mut self, message: DiagnosticMessage) -> Diagnostic {
        self.messages.push(message);
        self
    }

    pub fn child(mut self, child: ChildDiagnostic) -> Diagnostic {
        self.children.push(child);
        self
    }

    pub fn primary_span(mut self, span: SpannedSource) -> Diagnostic {
        self.spans.push_primary(span);
        self
    }

    pub fn label_span(mut self, span: SpanWithLabel) -> Diagnostic {
        self.spans.push_with_label(span);
        self
    }
}

impl ChildDiagnostic {
    /// Creates a new [`ChildDiagnostic`] with the given `category` and `messages`.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::Category;
    /// use calsc_diagnostics::diags::ChildDiagnostic;
    ///
    /// let child: ChildDiagnostic = ChildDiagnostic::new(Category::Hide);
    /// ```
    ///
    #[inline]
    pub const fn new(category: Category) -> ChildDiagnostic {
        Self {
            category,
            messages: vec![],
            spans: DiagnosticSpans::new(),
        }
    }

    pub fn message(mut self, message: DiagnosticMessage) -> ChildDiagnostic {
        self.messages.push(message);

        self
    }

    pub fn primary_span(mut self, primary_span: SpannedSource) -> ChildDiagnostic {
        self.spans.push_primary(primary_span);
        self
    }

    pub fn label_span(mut self, label_span: SpanWithLabel) -> ChildDiagnostic {
        self.spans.push_with_label(label_span);
        self
    }
}
