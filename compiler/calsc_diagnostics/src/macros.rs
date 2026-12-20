//!
//! Definitions related to macros!
//!

/// Defines the latch of the diagnostic. This is mostly an utility.
///
/// You must pass a code block to this macro, `$prop` defines whatever to do with the
/// [`Diagnostic`](calsc_diagnostics::Diagnostic) it was given.
#[macro_export]
macro_rules! diag_latch {
    ($def: block) => {
        macro_rules! diag_emit {
            ($prop: tt) => {
                $def
            };
        }
    };
}

/// Converts a [`calsc_diagnostics::IntoDiagnostic`] into a [`Diagnostic`](calcs_diagnostics::Diagnostic).
#[macro_export]
macro_rules! diag {
    ($prop: expr) => {
        calsc_diagnostics::IntoDiagnostic::into_diag($prop);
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
    (global $prop: expr) => {{
        calsc_diagnostics::emit::global_emit(&[&calsc_diagnostics::diag!($prop)]);
        calsc_diagnostics::DiagOutput::GlobalAborted
    }};

    (local $prop: expr) => {{
        let diag = calsc_diagnostics::diag!($prop);
        diag_emit!(&diag);
        calsc_diagnostics::DiagOutput::LocalAborted(Box::new(diag))
    }};

    (delayed $prop: expr) => {{ calsc_diagnostics::DiagOutput::Delayed(Box::new(calsc_diagnostics::diag!($prop))) }};
}
