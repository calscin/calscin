use crate::{Diagnostic, DiagnosticCode};

pub struct Title<'a> {
    pub(crate) code: DiagnosticCode,
    pub(crate) text: &'a str,
    pub(crate) is_primary: bool,
}

impl Diagnostic {
    pub fn pretty_title(&self) -> Title<'_> {
        Title {
            code: self.code.clone(),
            text: &self.name,
            is_primary: true,
        }
    }
}
