use crate::Diagnostic;

pub trait IntoDiagnostic {
    fn into_diag(&self) -> Diagnostic;
}
