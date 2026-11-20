//!
//! Internal compiler utilities used by various crates of the compiler.
//!
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]
#![cfg_attr(feature = "unstables", feature(const_trait_impl))]

#[cfg(any(feature = "maths", doc))]
pub mod maths;

#[cfg(any(feature = "str", doc))]
pub mod str;

pub mod macros;
