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
