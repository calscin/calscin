//!
//! Definitions related to Diagnostic codes.
//!

pub mod level;
pub use level::Level;

/// The *category* of the code.
/// It can either be without a category, fully hidden or have a [`Level`] as a category.
///
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    /// Makes the code fully hidden.
    Hide,

    /// Makes the code appear without a category
    Categoryless,

    /// Binds a level as the category.
    Level(Level),
}

/// Represents the code of a diagnostic.
#[derive(Clone, Debug, PartialEq)]
pub struct DiagnosticCode {
    /// The numeric code (if there's one) of the Diagnostic code.
    pub code: Option<usize>,

    /// The category of the code.
    pub category: Category,
}

impl DiagnosticCode {
    /// Creates a [`DiagnosticCode`] with the given `code` and `level`.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::code::{DiagnosticCode, Level};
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
    /// use calsc_diagnostics::code::DiagnosticCode;
    ///
    /// let code: DiagnosticCode = DiagnosticCode::categoryless(123);
    /// ```
    ///
    pub const fn categoryless(code: usize) -> DiagnosticCode {
        Self {
            code: Some(code),
            category: Category::Categoryless,
        }
    }

    /// Creates a hidden [`DiagnosticCode`].
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::code::DiagnosticCode;
    ///
    /// let code: DiagnosticCode = DiagnosticCode:hidden();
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
    pub fn pretty_name(&self) -> &'static str {
        match self {
            Self::Categoryless => "diagnostic",
            Self::Hide => "",
            Self::Level(lv) => lv.pretty_name(),
        }
    }

    pub fn pretty_prefix(&self) -> char {
        match self {
            Self::Hide | Self::Categoryless => ' ',
            Self::Level(lv) => lv.code_prefix(),
        }
    }
}
