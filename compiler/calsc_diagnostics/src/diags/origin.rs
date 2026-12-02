use core::panic;
use std::borrow::Cow;

#[derive(Debug)]
pub struct DiagnosticOrigin {
    pub file: Cow<'static, str>,
    pub line: u32,
    pub col: u32,
}

impl DiagnosticOrigin {
    #[inline(always)]
    pub fn from_location(loc: &'static panic::Location<'static>) -> DiagnosticOrigin {
        Self {
            file: loc.file().into(),
            line: loc.line(),
            col: loc.column(),
        }
    }

    #[track_caller]
    pub fn caller() -> DiagnosticOrigin {
        Self::from_location(panic::Location::caller())
    }
}
