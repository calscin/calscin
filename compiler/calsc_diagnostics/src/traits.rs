use crate::{Diagnostic, diags::ChildDiagnostic};

pub trait IntoDiagnostic {
    fn into_diag(&self) -> Diagnostic;
}

pub trait IntoChildDiagnostic {
    fn into_child(&self) -> ChildDiagnostic;
}
