//!
//! Crate that introduces the diagnostic (most commonly named the error system) of the Calscin compiler!
//!

pub mod diags;
mod level;
pub mod span;

pub use level::Level;
