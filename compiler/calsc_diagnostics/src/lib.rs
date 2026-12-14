//!
//! Definitions related to the diagnostic / error system of the Calscin
//! compiler.
//!
//! Diagnostics are represented using the [`Diagnostic`] struct, each diagnostic
//! has a code [`DiagnosticCode`] which is composed of a numeric identifier and a [`Level`] (or category).
//!
//! Check out [`Diagnostic`] for more information.
//!
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]
#![warn(missing_docs)]

pub mod code;
pub mod diags;
pub mod emit;

#[cfg(feature = "pretty_emitter")]
pub mod pretty;

#[cfg(feature = "ansi_styling")]
pub mod ansi;

pub use code::{DiagnosticCode, level::Level};
pub use diags::{
    ChildDiagnostic, Diagnostic, DiagnosticMessage,
    spans::{DiagnosticSpans, SpanWithLabel},
};

/// The category of a given message / title within a diagnostic.
///
/// Note that [`Category`] is used for both Diagnostic *titles* and messages
/// and is thus global.
///
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    /// Makes the categorized element hidden.
    ///
    /// This only works within a [`DiagnosticCode`] and will have no effect with a
    /// Diagnostic message / title.
    ///
    Hide,

    /// Makes the thing appear with a "misc" diagnostic category.
    ///
    /// This also might render as no category at all for some usages.
    ///
    CategoryLess,

    /// Makes the message / title appear as a info.
    ///
    /// This usually also adds a "info: " prefix before the message.
    ///
    Info,

    /// Uses a diagnostic [`Level`] as a category.
    /// This is generally used within [`DiagnosticCode`] to give the level to the code.
    ///
    /// This will also add a prefix in most cases (like "error: " for [`Level::Error`]).
    /// The prefix is given by [`Level::pretty_name`].
    ///
    Level(Level),
}

/// Trait implemented by *errors* and other diagnostic-representing types.
/// This trait allows to convert the instance into a [`Diagnostic`].
///
/// This is mainly implemented by `#[derive(Diagnostic)]` and should
/// rarely be manually implemented.
///
pub trait IntoDiagnostic {
    /// Consumes `self` and makes an [`Diagnostic`] out of it.
    fn into_diag(&self) -> Diagnostic;
}

/// Trait implemented by child / *error* details and other child diagnostic-representing types.
/// This trait allows to convert the instance into a [`ChildDiagnostic`].
///
/// This mainly implemented by `#[derive(ChildDiagnostic)]` and should
/// rarely be manually implemented.
///
pub trait IntoChildDiagnostic {
    /// Consumes `self` and makes an [`ChildDiagnostic`] out of it.
    fn into_child(&self) -> ChildDiagnostic;
}

impl Category {
    /// Creates a new [`Category::Hide`] category.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::Category;
    ///
    /// assert_eq!(Category::hidden(), Category::Hide);
    /// ```
    ///
    pub const fn hidden() -> Category {
        Category::Hide
    }

    /// Creates a [`Category`] without any category (categoryless).
    /// This creates a [`Category::CategoryLess`].
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::Category;
    ///
    /// assert_eq!(Category::categoryless(), Category::CategoryLess);
    /// ```
    ///
    pub const fn categoryless() -> Category {
        Category::CategoryLess
    }

    /// Creates a new category used to categorize informations.
    /// This creates a [`Category::Info`].
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::Category;
    ///
    /// assert_eq!(Category::info(), Category::Info);
    /// ```
    ///
    pub const fn info() -> Category {
        Category::Info
    }

    /// Creates a Category with the associated Level.
    /// This creates a [`Category::Level`] with the given [`Level`].
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::{Category, Level};
    ///
    /// assert_eq!(Category::level(Level::Error), Category::Level(Level::Error));
    /// ```
    ///
    pub const fn level(lv: Level) -> Category {
        Category::Level(lv)
    }
}
