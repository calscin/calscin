//!
//! Definitions related to a diagnostic's level (like error, warn, ...).
//!

/// Represents the *level* of the diagnostic.
/// A diagnostic level can also be called the *dangerosity* of the diagnostic.
///
/// There are currently the following levels (sorted by dangerosity):
/// 1. Bug
/// 2. Critical Error
/// 3. Error
/// 4. Warning
/// 5. Info
///
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum Level {
    /// Represents a diagnostic that is caused by a *compiler bug*.
    /// This almost always implies a **critical error** that should be fixed immediately.
    ///
    /// Emiting a diagnostic with this level **will always** stop the compiler immediately.
    ///
    Bug,

    /// Represents a *critical error* that happened during *compilation*.
    /// This shouldn't really represent a *compiler bug* but some external unrecoverable error (like *an IO error*).
    ///
    /// Is displayed like an error.
    ///
    /// Emitting a diagnostic with this level **will always** stop the compiler immediately.
    ///
    CriticalError,

    /// Represents a mere *error* that happened during *compilation*.
    /// This should represent *language errors* rather than *compiler errors*.
    Error,

    /// Represents a simple *warning* that happened during *compilation*.
    /// This should represent *language warningsq* rather than *compiler warnings*.
    Warning,

    /// Represents a simple *information* that happened during *compilation*. Is also used alongside other diagnostics to give more context.
    /// This should represent *information from language* rather than *compiler debug info*
    Info,
}

impl Level {
    /// Determines if encountering a diagnostic of this level should automatically stop the compilation attempt.
    ///
    /// *Note that this behavior can be overriden upon diagnostic creation*.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::Level;
    ///
    /// assert!(Level::Bug.should_stop());
    /// assert!(Level::CriticalError.should_stop());
    /// assert!(!Level::Error.should_stop());
    /// assert!(!Level::Warning.should_stop());
    /// assert!(!Level::Info.should_stop());
    /// ```
    ///
    #[inline]
    pub const fn should_stop(&self) -> bool {
        matches!(self, Self::Bug | Self::CriticalError)
    }

    /// Determines the prefix of the diagnostic level within an *error code*.
    /// This is notably used for *error code* displaying.
    ///
    /// # Example
    /// ```
    /// use calsc_errs::Level;
    ///
    /// assert_eq!(Level::Bug.code_prefix(), "B");
    /// assert_eq!(Level::CriticalError.code_prefix(), "E");
    /// assert_eq!(Level::Error.code_prefix(), "E");
    /// assert_eq!(Level::Warning.code_prefix(), "W");
    /// assert_eq!(Level::Info.code_prefix(), "I");
    /// ```
    ///
    #[inline]
    pub const fn code_prefix(&self) -> &'static str {
        match self {
            Self::Bug => "B",
            Self::CriticalError => "E",
            Self::Error => "E",
            Self::Warning => "W",
            Self::Info => "I",
        }
    }
}
