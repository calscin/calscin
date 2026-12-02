use crate::{
    code::{Category, DiagnosticCode, level::Level},
    diags::spans::DiagnosticSpans,
};

pub mod spans;

#[derive(Debug)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub messages: Vec<DiagnosticMessage>,

    pub spans: DiagnosticSpans,

    pub children: Vec<ChildDiagnostic>,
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
