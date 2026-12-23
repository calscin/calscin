//!
//! Definitions related to macros!
//!

/// Converts a [`calsc_diagnostics::IntoDiagnostic`] into a [`Diagnostic`](calcs_diagnostics::Diagnostic).
#[macro_export]
macro_rules! diag {
    ($prop: expr) => {
        calsc_diagnostics::IntoDiagnostic::into_diag($prop)
    };
}

/// Emits the given diagnostic *"prop"* globally or within the emitting latch depending on
/// the chosen mode.
///
/// This macro also outputs a [`DiagOutput`](calsc_diagnostics::DiagOutput) so it can be used greatly with
/// [`Diagnosed`](calsc_diagnostic::Diagnosed)!
///
/// # Modes
/// ## `emit global`
/// Global emit allows for emitting something without any latch or emitter existing by using the [`global_emit`](calsc_diagnostics::emit::global_emit) function.
/// Note that this only supports Diagnostics without spans.
///
/// Using this will naturally abort the compiling attempt
///
/// # `emit local`
/// Local emit emits the diagnostic through the latched emitter and then will return something indicating the local compiling process (like an AST node) was aborted.
///
/// # `emit delayed`
/// This simply returns a Diagnostic marked as *to be emitted later* / *delayed*.
///
#[macro_export]
macro_rules! emit {
    (global $prop: expr) => {{ calsc_diagnostics::DiagOutput::GlobalUnwindAbort(Box::new(calsc_diagnostics::diag!($prop))) }};

    (blind $prop: expr) => {{
        calsc_diagnostics::emit::global_emit(calsc_diagnostics::diag!($prop));
        unreachable!()
    }};

    (local $prop: expr) => {{ calsc_diagnostics::DiagOutput::PreLocalAbort(Box::new(calsc_diagnostics::diag!($prop))) }};

    (delayed $prop: expr) => {{ calsc_diagnostics::DiagOutput::Delayed(Box::new(calsc_diagnostics::diag!($prop))) }};
}
