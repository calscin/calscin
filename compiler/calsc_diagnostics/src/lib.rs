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
pub use diags::Diagnostic;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    /// Makes the thing hidden
    Hide,

    /// Makes the thing appear with a "misc" diagnostic category.
    CategoryLess,

    /// Makes the message / title appear as a info.
    Info,

    /// Sets the diagnostic level for the given element.
    Level(Level),
}

impl Category {
    pub const fn hidden() -> Category {
        Category::Hide
    }

    pub const fn categoryless() -> Category {
        Category::CategoryLess
    }

    pub const fn info() -> Category {
        Category::Info
    }

    pub const fn level(lv: Level) -> Category {
        Category::Level(lv)
    }
}
