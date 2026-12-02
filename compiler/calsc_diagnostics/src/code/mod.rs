use crate::code::level::Level;

pub mod level;

#[derive(Clone, Debug, PartialEq)]
pub struct DiagnosticCode {
    pub code: usize,

    pub level: Option<Level>,
}

impl DiagnosticCode {
    pub const fn with_level(code: usize, level: Level) -> DiagnosticCode {
        Self {
            code,
            level: Some(level),
        }
    }

    pub const fn new(code: usize) -> DiagnosticCode {
        Self { code, level: None }
    }
}
