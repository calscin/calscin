//!
//! Definitions related to Diagnostic codes.
//!

pub mod level;
pub use level::Level;

use crate::Category;

/// Represents the code of a diagnostic.
#[derive(Clone, Debug, PartialEq)]
pub struct DiagnosticCode {
    /// The numeric code (if there's one) of the Diagnostic code.
    pub code: Option<usize>,

    /// The category of the code.
    pub category: Category,
}

impl DiagnosticCode {
    /// Creates a [`DiagnosticCode`] with the given `code` and `category`.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::{DiagnosticCode, Category};
    ///
    /// let code: DiagnosticCode = DiagnosticCode::new(None, Category::hidden());
    ///
    pub const fn new(code: Option<usize>, category: Category) -> DiagnosticCode {
        Self { code, category }
    }

    /// Creates a [`DiagnosticCode`] with the given `code` and `level`.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::{DiagnosticCode, Level};
    ///
    /// let code: DiagnosticCode = DiagnosticCode::with_level(123, Level::Bug);
    /// ```
    ///
    pub const fn with_level(code: usize, level: Level) -> DiagnosticCode {
        Self {
            code: Some(code),
            category: Category::Level(level),
        }
    }

    /// Creates a [`DiagnosticCode`] without a category.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::DiagnosticCode;
    ///
    /// let code: DiagnosticCode = DiagnosticCode::categoryless(123);
    /// ```
    ///
    pub const fn categoryless(code: usize) -> DiagnosticCode {
        Self {
            code: Some(code),
            category: Category::CategoryLess,
        }
    }

    /// Creates a hidden [`DiagnosticCode`].
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::code::DiagnosticCode;
    ///
    /// let code: DiagnosticCode = DiagnosticCode::hidden();
    /// ```
    ///
    pub const fn hidden() -> DiagnosticCode {
        Self {
            code: None,
            category: Category::Hide,
        }
    }
}

impl Category {
    /// Returns the *pretty name* representing the Category.
    /// This is sometimes used as a prefix by some emitters.
    ///
    /// See:
    /// - [`Level::pretty_name`]
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::Category;
    ///
    /// assert_eq!(Category::CategoryLess.pretty_name(), "diagnostic");
    /// assert_eq!(Category::Info.pretty_name(), "info");
    /// ```
    ///
    pub fn pretty_name(&self) -> &'static str {
        match self {
            Self::CategoryLess => "diagnostic",
            Self::Hide => "",
            Self::Level(lv) => lv.pretty_name(),
            Self::Info => "info",
        }
    }

    /// Returns the *pretty prefix* representing the Category.
    /// This is mostly used for [`DiagnosticCode`] formatting.
    ///
    /// See:
    /// - [`Level::code_prefix`]
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::{Category, Level};
    ///
    /// assert_eq!(Category::Level(Level::Bug).pretty_prefix(), 'B');
    /// ```
    pub fn pretty_prefix(&self) -> char {
        match self {
            Self::Hide | Self::CategoryLess => ' ',
            Self::Level(lv) => lv.code_prefix(),
            Self::Info => ' ',
        }
    }
}
