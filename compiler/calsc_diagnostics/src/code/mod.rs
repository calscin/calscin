use crate::code::level::Level;

pub mod level;

#[derive(Clone, Debug, PartialEq)]
pub enum Category {
    Hide,
    Categoryless,
    Level(Level),
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiagnosticCode {
    pub code: Option<usize>,

    pub category: Category,
}

impl DiagnosticCode {
    pub const fn with_level(code: usize, level: Level) -> DiagnosticCode {
        Self {
            code: Some(code),
            category: Category::Level(level),
        }
    }

    pub const fn categoryless(code: usize) -> DiagnosticCode {
        Self {
            code: Some(code),
            category: Category::Categoryless,
        }
    }

    pub const fn hidden() -> DiagnosticCode {
        Self {
            code: None,
            category: Category::Hide,
        }
    }
}
