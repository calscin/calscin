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

#![warn(missing_docs)]

pub mod code;
pub mod diags;
pub mod emit;

#[cfg(feature = "pretty_emitter")]
pub mod pretty;

pub use code::{DiagnosticCode, level::Level};
pub use diags::Diagnostic;
