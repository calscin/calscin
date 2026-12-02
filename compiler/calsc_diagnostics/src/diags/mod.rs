use crate::code::{DiagnosticCode, level::Level};

#[derive(Debug)]
pub struct Diagnostic {
    pub code: DiagnosticCode,

    pub messages: Vec<DiagnosticMessage>,
}

#[derive(Debug)]
pub struct DiagnosticMessage(pub String, pub MsgCategory);

#[derive(Clone, Debug, PartialEq)]
pub enum MsgCategory {
    Info,
    Help,
    Level(Level),
}
