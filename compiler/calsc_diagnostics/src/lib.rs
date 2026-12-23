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
mod macros;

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
    fn into_diag(self) -> Diagnostic;
}

/// Trait implemented by child / *error* details and other child diagnostic-representing types.
/// This trait allows to convert the instance into a [`ChildDiagnostic`].
///
/// This mainly implemented by `#[derive(ChildDiagnostic)]` and should
/// rarely be manually implemented.
///
pub trait IntoChildDiagnostic {
    /// Consumes `self` and makes an [`ChildDiagnostic`] out of it.
    fn into_child(self) -> ChildDiagnostic;
}

/// Represents the *error-ing* side of an element that might output some diagnostics as error.
/// Notably, this handles for multiple states and distributions of the errors.
///
/// Furthermore, some output kinds have two states: `pre` and `handled`.
/// `pre` is before the diagnostic has been emitted, any *step* seeing a `pre` should thus emit
/// it and convert the result into an `handled`.
///
/// The different types of handling are as follows.
///
/// The *Global `Unwind`* (**PRE** [`DiagOutput::GlobalUnwindAbort`]) abort is the most common way of
/// emitting Diagnostics that behave like *compiler bugs* (bugs that cause the compiler itself to be
/// within invalid state). For a more *instant* solution, use the *Global `Blind`* abort which will instantly
/// emit and terminate even before reaching the *group parsing* function.
///
/// For diagnostics that should invalidate only the current *group*, use the *Local* (**PRE** [`DiagOutput::PreLocalAbort`], **HANDLED** [`DiagOutput::HandledLocalAbort`]) abort. This one is especially made to invalidate the entire *group* (like for example an AST expression) without invalidating the whole attempt, causing the errored group to just be *skipped*.
///
/// Additionally, the *Delayed* (**PRE** [`DiagOutput::Delayed`], **HANDLED** [`DiagOutput::HandledDelayed`]) abort is a deprecated abort mode
/// that closely mirrors *Local abort* and will be removed in the future.
///
/// ## Global (Unwind) Abort lifetime
/// The lifetime of a global abort:
/// ```text Upon creation:
/// -----------------
/// |               |       
/// | pre emittion  | -> specialized parsing
/// |               | function
/// -----------------
///       |
///       |
///       |
///       | specialized parsing -> group parsing
///       |
///       |
///       |
/// -----------
/// |         |
/// | emitter | -> group parsing function
/// |         | emits the diagnostic
/// -----------
///      *
///      * -> emitter shutdowns the compiler process /
///      * attempt right after emitting
///      *
///      *
///   unreachable  
/// ```
///
/// ## Global (Blind) lifetime
/// ```text
/// ----------------
/// |              |
/// | pre emittion | -> specialized parsing
/// |              | function
/// ----------------
///      *
///      * -> immediately emits the diagnostic
///      * and terminates the compiling
///      * attempte
///      *
///      *
///   unreachable
/// ```
///
/// ## Local Abort lifetime
/// The lifetime of a local abort:
/// ```text
/// ----------------
/// |              |
/// | pre emittion | -> specialized parsing
/// |              | function
/// ----------------
///      |
///      |
///      |
///      | specialized parsing -> group parsing
///      |
///      |
///      |
/// -----------
/// |         |
/// | emitter | -> master parsing function
/// |         | emits the diagnostic
/// -----------
///      ?
///      ?
///      ? -> skips the rest of the "parsing group"
///      ? (eg: AST line) and returns to the master
///      ?
///      ? -> returns  HANDLED local
///      ?
///      ?
/// ------------------
/// |                |
/// | master parsing |  -> handles the "HANDLED local" by
/// |                |  "ignoring" the errored group
/// ------------------
///      |
///      | -> Handles the next
///      | group
///      |
///    .....
/// ```
///
/// ## Delayed Lifetime
/// Delayed works similarly to *Local abort* and might be deleted if
/// truly useless.
///
///
#[derive(Debug)]
pub enum DiagOutput {
    /// A local aborting within the **PRE** stage (before emit consumption).
    PreLocalAbort(Box<Diagnostic>),

    /// A delayed aborting within the **PRE** stage (before emit consumption).
    /// This is mostly equivalent to Local aborting and is an artifact of the old
    /// Lexer diagnostic handling.
    #[deprecated = "Artifact of earlier Lexer diagnostic handling systems. Will be deleted if useless"]
    Delayed(Box<Diagnostic>),

    /// The global unwind aborting **PRE** stage (**HANDLED** doesn't exist since the attempt
    /// will be terminated before).
    GlobalUnwindAbort(Box<Diagnostic>),

    /// A local aborting within the **HANDLED** stage (after emit consumption).
    HandledLocalAbort,

    /// A delayed aborting within the **HANDLED** stage (after emit consumption).
    /// This is mostly equivalent to Local aborting and is an artifact of the old
    /// Lexer diagnostic handling.
    #[deprecated = "Artifact of earlier Lexer diagnostic handling systems. Will be deleted if useless"]
    HandledDelayed,
}

/// The standard return type to use with elements potentially returning diagnostics on top of some value.
///
/// # See
/// - [`DiagOutput`]
///
pub type Diagnosed<K> = Result<K, DiagOutput>;

/// A type to represent cases where a diagnostic is guaranteed to be thrown!.
/// This is intentionally compatible with [`Diagnosed`].
///
/// *This might use the never type or similar in the future*
///
/// # See
/// - [`DiagOutput`]
/// - [`Diagnosed`]
///
pub type AlwaysDiagnostic = Result<(), DiagOutput>;

/// A type to represent cases where a diagnostic *may* be thrown but never another value.
///
/// # See
/// - [`DiagOutput`]
///
pub type MaybeDiagnostic = Option<DiagOutput>;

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

    /// Determines if a generic diagnostic with the given category should globally abort the compiling attempt upon emittion.
    pub fn is_globally_aborting(&self) -> bool {
        match &self {
            &Category::Level(lv) => lv.globally_aborting(),
            _ => false,
        }
    }
}
