//!
//! Crate that introduces the diagnostic (most commonly named the error system) of the Calscin compiler!
//!

#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, feature(doc_notable_trait))]

pub mod diags;

#[cfg(feature = "fmt")]
pub mod fmt;

pub mod emitter;
pub mod level;

use std::ptr::NonNull;

use calsc_span::SpanContext;
pub use diags::{Diagnostic, DiagnosticCode};
pub use level::Level;

pub struct DiagnosticEmitContext {
    pub spans: NonNull<SpanContext>,
}
