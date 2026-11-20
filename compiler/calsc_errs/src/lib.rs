//!
//! Crate that introduces the diagnostic (most commonly named the error system) of the Calscin compiler!
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]

pub mod diags;
mod level;
pub mod span;

pub use level::Level;
