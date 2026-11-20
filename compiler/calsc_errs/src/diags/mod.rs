//!
//! Definitions related to diagnostic themselves, their creation and more.
//!

mod code;

pub use code::*;

#[cfg(feature = "origin")]
pub mod origin;

pub mod span;

#[cfg(feature = "origin")]
use crate::diags::origin::DiagEmittedLocation;

use crate::{Level, diags::span::DiagSpans};

#[derive(Debug)]
pub struct Diagnostic<'source> {
    /// The diagnostic level emitted by such diagnostic.
    pub level: Level,

    /// The messages of the diagnostic
    pub messages: Vec<String>,

    /// The optional *error code* of the diagnostic.
    pub code: Option<DiagnosticCode>,

    /// The spans that the diagnostic refers to.
    pub spans: DiagSpans<'source>,

    /// Diagnostic children
    pub children: Vec<ChildDiagnostic<'source>>,

    #[cfg(feature = "origin")]
    origin: DiagEmittedLocation,
}

#[derive(Debug)]
pub struct ChildDiagnostic<'source> {
    /// The level of the child
    pub level: Level,

    pub messages: Vec<String>,

    /// The spans that the diagnostic child refers to.
    pub spans: DiagSpans<'source>,
}

impl<'source> Diagnostic<'source> {
    #[cfg_attr(feature = "origin", track_caller)]
    pub fn new(level: Level, message: String) -> Self {
        Self::new_with_messages(level, vec![message])
    }

    #[cfg_attr(feature = "origin", track_caller)]
    pub fn new_with_messages(level: Level, messages: Vec<String>) -> Self {
        Self {
            level,
            messages,
            code: None,
            spans: DiagSpans::new(),
            children: vec![],

            #[cfg(feature = "origin")]
            origin: DiagEmittedLocation::caller(),
        }
    }
}
