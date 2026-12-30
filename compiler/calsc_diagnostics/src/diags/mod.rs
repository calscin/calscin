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

    /// Upon emition Dianostics may *abort*.
    /// Aborting means *terminating* the current compilation attempt (*not only the current step but the entire attempt*).
    ///
    /// This aborting mechanic is notably used for **Bug** diagnostics.
    ///
    /// This field controls if this diagnostic aborts even if it's category isn't supposed to.
    /// Setting this field to `true` means emiting this Diagnostic will always make the compiler *abort*.
    ///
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

    /// Appends a `message` to the messages stored within the current [`Diagnostic`].
    ///
    /// *This is a builder function and doesn't create another Diagnostic*.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::{Diagnostic, DiagnosticCode, Category, DiagnosticMessage};
    ///
    /// let diagnostic: Diagnostic = Diagnostic::new(DiagnosticCode::hidden(), "peak title".to_string())
    ///     .message(DiagnosticMessage("hey!".to_string(), Category::Hide));
    /// ```
    ///
    pub fn message(mut self, message: DiagnosticMessage) -> Diagnostic {
        self.messages.push(message);
        self
    }

    /// Appends a new [`ChildDiagnostic`] `child` to the children stored within the current [`Diagnostic`].
    ///
    /// *This is a builder function and doesn't create another Diagnostic*.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::{Diagnostic, ChildDiagnostic, DiagnosticCode, Category};
    ///
    /// let diagnostic: Diagnostic = Diagnostic::new(DiagnosticCode::hidden(), "peak title".to_string())
    ///     .child(ChildDiagnostic::new(Category::Hide));
    /// ```
    ///
    pub fn child(mut self, child: ChildDiagnostic) -> Diagnostic {
        self.children.push(child);
        self
    }

    /// Appends a new primary span `span` to the spans stored within the current [`Diagnostic`].
    ///
    /// *This is a builder function and doesn't create another Diagnostic*.
    ///
    /// # Example
    /// ```no_run
    /// use calsc_diagnostics::{Diagnostic, DiagnosticCode};
    /// use calsc_span::{Span, SpanContext, map::SourceMapFileIdx, SpannedSource};
    ///
    /// let mut ctx = SpanContext::new();
    /// let fidx = ctx.source_map.append_load("test.txt".into())
    ///     .expect("Couldn't load file!");
    ///
    /// let span: Span = Span::new(0, 25).unwrap();
    /// let span: SpannedSource = SpannedSource::new(span, fidx);
    ///
    /// let diagnostic: Diagnostic = Diagnostic::new(DiagnosticCode::hidden(), "peak title".to_string())
    ///     .primary_span(span);
    /// ```
    ///
    pub fn primary_span(mut self, span: SpannedSource) -> Diagnostic {
        self.spans.push_primary(span);
        self
    }

    /// Appends a new *"context"* span `span` to the spans stored within the current [`Diagnostic`].
    ///
    /// *This is a builder function and doesn't create another Diagnostic*.
    ///
    /// # Example
    /// ```no_run
    /// use calsc_diagnostics::{Diagnostic, DiagnosticCode, SpanWithLabel};
    /// use calsc_span::{Span, SpanContext, map::SourceMapFileIdx, SpannedSource};
    ///
    /// let mut ctx = SpanContext::new();
    /// let fidx = ctx.source_map.append_load("test.txt".into())
    ///     .expect("Couldn't load file!");
    ///
    /// let span: Span = Span::new(0, 25).unwrap();
    /// let span: SpannedSource = SpannedSource::new(span, fidx);
    ///
    /// let diagnostic: Diagnostic = Diagnostic::new(DiagnosticCode::hidden(), "peak title".to_string())
    ///     .label_span(SpanWithLabel::new(span, "label :3".to_string()));
    /// ```
    ///
    pub fn label_span(mut self, span: SpanWithLabel) -> Diagnostic {
        self.spans.push_with_label(span);
        self
    }

    /// Determines if the given diagnostic will trigger a *global abortion* of the compiling attempt.
    ///
    /// This determined using the Diagnostic's category (*eg: a bug diagnostic will most likely abort*)
    /// and the forced aborting setting (*having it will always make the diag abort*).
    ///
    pub fn is_globally_aborting(&self) -> bool {
        self.forced_abort || self.code.category.is_globally_aborting()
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

    /// Appends a `message` to the messages stored within the current [`ChildDiagnostic`].
    ///
    /// *This is a builder function and doesn’t create another ChildDiagnostic.*
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::{ChildDiagnostic, Category, DiagnosticMessage};
    ///
    /// let child = ChildDiagnostic::new(Category::Hide)
    ///     .message(DiagnosticMessage("hey!".to_string(), Category::Hide));
    /// ```
    ///
    pub fn message(mut self, message: DiagnosticMessage) -> ChildDiagnostic {
        self.messages.push(message);

        self
    }

    /// Appends a new primary span `span` to the spans stored within the current [`ChildDiagnostic`].
    ///
    /// *This is a builder function and doesn’t create another ChildDiagnostic.*
    ///
    /// # Example
    /// ```dont_run
    /// use calsc_diagnostics::{ChildDiagnostic, Category};
    /// use calsc_span::{Span, SpanContext, map::SourceMapFileIdx, SpannedSource};
    ///
    /// let mut ctx = SpanContext::new();
    /// let fidx = ctx.source_map.append_load("test.txt".into())
    ///     .expect("Couldn't load file!");
    ///
    /// let span: Span = Span::new(0, 25).unwrap();
    /// let span: SpannedSource = SpannedSource::new(span, fidx);
    ///
    /// let child: ChildDiagnostic = ChildDiagnostic::new(Category::Hide)
    ///     .primary_span(span);
    /// ```
    ///
    pub fn primary_span(mut self, primary_span: SpannedSource) -> ChildDiagnostic {
        self.spans.push_primary(primary_span);
        self
    }

    /// Appends a new *"context"* span `span` to the spans stored within the current [`ChildDiagnostic`].
    ///
    /// *This is a builder function and doesn’t create another ChildDiagnostic.*
    ///
    /// # Example
    /// ```dont_run
    /// use calsc_diagnostics::{ChildDiagnostic, Category, SpanWithLabel};
    /// use calsc_span::{Span, SpanContext, map::SourceMapFileIdx, SpannedSource};
    ///
    /// let mut ctx = SpanContext::new();
    /// let fidx = ctx.source_map.append_load("test.txt".into())
    ///     .expect("Couldn't load file!");
    ///
    /// let span: Span = Span::new(0, 25).unwrap();
    /// let span: SpannedSource = SpannedSource::new(span, fidx);
    ///
    /// let child: ChildDiagnostic = ChildDiagnostic::new(Category::Hide)
    ///     .label_span(SpanWithLabel::new(span, "label meow".to_string()));
    /// ```
    ///
    pub fn label_span(mut self, label_span: SpanWithLabel) -> ChildDiagnostic {
        self.spans.push_with_label(label_span);
        self
    }
}

impl DiagnosticMessage {
    /// Checks if this message has a [`Category`] that comes with a style to display.
    pub fn has_style(&self) -> bool {
        !matches!(self.1, Category::Hide | Category::CategoryLess)
    }
}
