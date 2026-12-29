//!
//! Definitions related to macros!
//!

/// Converts a [`crate::IntoDiagnostic`] into a [`Diagnostic`](crate::Diagnostic).
#[macro_export]
macro_rules! diag {
    ($prop: expr) => {
        calsc_diagnostics::IntoDiagnostic::into_diag($prop)
    };
}

/// Emits the given diagnostic with the given mode.
///
/// This macro also outputs a [`DiagOutput`](crate::DiagOutput) so it can be used greatly with
/// [`Diagnosed`](crate::Diagnosed)!
///
#[macro_export]
macro_rules! emit {
    (blind $prop: expr) => {{
        calsc_diagnostics::emit::global_emit(&[calsc_diagnostics::diag!($prop)]);
        unreachable!()
    }};

    (unwind $prop: expr) => {{ calsc_diagnostics::DiagOutput::GlobalUnwindAbort(Box::new(diag!($prop))) }};

    (local $prop: expr) => {{
        let diag = calsc_diagnostics::diag!($prop);
        calsc_diagnostics::DiagOutput::PreLocalAbort(Box::new(diag))
    }};
}
