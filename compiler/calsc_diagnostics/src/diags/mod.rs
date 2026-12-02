#[cfg(feature = "diag_origin_track")]
use crate::diags::origin::DiagnosticOrigin;

use crate::{
    code::{Category, DiagnosticCode, level::Level},
    diags::spans::DiagnosticSpans,
};

pub mod spans;

#[cfg(feature = "diag_origin_track")]
pub mod origin;

#[derive(Debug)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub messages: Vec<DiagnosticMessage>,

    pub spans: DiagnosticSpans,

    pub children: Vec<ChildDiagnostic>,

    #[cfg(feature = "diag_origin_track")]
    pub origin: DiagnosticOrigin,
}

#[derive(Debug)]
pub struct ChildDiagnostic {
    pub category: Category,
    pub messages: Vec<DiagnosticMessage>,

    pub spans: DiagnosticSpans,
}

#[derive(Debug)]
pub struct DiagnosticMessage(pub String, pub MsgCategory);

#[derive(Clone, Debug, PartialEq)]
pub enum MsgCategory {
    Info,
    Level(Level),
}
