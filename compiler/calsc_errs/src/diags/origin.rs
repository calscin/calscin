use core::panic;
use std::borrow::Cow;

#[derive(Debug)]
pub struct DiagEmittedLocation {
    file: Cow<'static, str>,
    line: u32,
    col: u32,
}

impl DiagEmittedLocation {
    pub fn from_location(loc: &'static panic::Location<'static>) -> DiagEmittedLocation {
        Self {
            file: loc.file().into(),
            line: loc.line(),
            col: loc.column(),
        }
    }

    #[cfg_attr(feature = "origin", track_caller)]
    pub fn caller() -> Self {
        Self::from_location(panic::Location::caller())
    }
}
