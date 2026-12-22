//!
//! Definitions related to diagnotics and the codes used to identify them.
//!

/// The level of a Diagnostic.
/// It can be explained as the "dangerosity" of the diagnostic.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Represents a diagnostic that is caused by a *compiler bug*.
    /// This almost always implies a **critical error** that should be fixed immediately.
    ///
    /// Emiting a diagnostic with this level **will always** stop the compiler immediately.
    ///
    Bug,

    /// Represents a mere *error* that happened during *compilation*.
    /// This should represent *language errors* rather than *compiler errors*.
    Error,

    /// Represents a simple *warning* that happened during *compilation*.
    /// This should represent *language warnings* rather than *compiler warnings*.
    Warning,

    /// Represents a simple *information* that happened during *compilation*. Is also used alongside other diagnostics to give more context.
    /// This should represent *information from language* rather than *compiler debug info*
    Info,
}

impl Level {
    /// Determines if when a diagnostic with this level is emitting, the compiler should abort the compilation.
    ///
    /// *Note that this behavior can be overriden upon diagnostic creation*.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::Level;
    ///
    /// assert!(Level::Bug.should_abort());
    /// assert!(!Level::Error.should_abort());
    /// assert!(!Level::Warning.should_abort());
    /// assert!(!Level::Info.should_abort());
    /// ```
    ///
    #[inline]
    pub const fn should_abort(&self) -> bool {
        matches!(self, Self::Bug)
    }

    /// Gets the *pretty* name of the Diagnostic Level.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::Level;
    ///
    /// assert_eq!(Level::Bug.pretty_name(), "bug");
    /// assert_eq!(Level::Error.pretty_name(), "error");
    /// assert_eq!(Level::Warning.pretty_name(), "warning");
    /// assert_eq!(Level::Info.pretty_name(), "info");
    /// ```
    ///
    #[inline]
    pub const fn pretty_name(&self) -> &'static str {
        match self {
            Self::Bug => "bug",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }

    /// Gets the one-letter prefix of the Diagnostic level.
    /// For instance in `E000`, `E` is the one-letter prefix.
    ///
    /// # Example
    /// ```
    /// use calsc_diagnostics::Level;
    ///
    /// assert_eq!(Level::Bug.code_prefix(), 'B');
    /// assert_eq!(Level::Error.code_prefix(), 'E');
    /// assert_eq!(Level::Warning.code_prefix(), 'W');
    /// assert_eq!(Level::Info.code_prefix(), 'I');
    /// ```
    ///
    #[inline]
    pub const fn code_prefix(&self) -> char {
        match self {
            Self::Bug => 'B',
            Self::Error => 'E',
            Self::Warning => 'W',
            Self::Info => 'I',
        }
    }

    /// Determines if a generic diagnostic with the given [`Level`] should immediately
    /// abort the global compiling attempt.
    #[inline]
    pub const fn globally_aborting(&self) -> bool {
        matches!(self, Self::Bug)
    }
}
