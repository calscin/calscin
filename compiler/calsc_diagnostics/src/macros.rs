//!
//! Definitions related to macros!
//!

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

#[macro_export]
macro_rules! diag {
    ($prop: expr) => {
        calsc_diagnostics::IntoDiagnostic::into_diag($prop);
    };
}

#[macro_export]
macro_rules! emit {
    (global $prop: expr) => {{
        calsc_diagnostics::emit::global_emit(&[&calsc_diagnostics::diag!($prop)]);
        calsc_diagnostics::DiagOutput::GlobalAborted
    }};

    (local $prop: expr) => {{
        let diag = calsc_diagnostics::diag!($prop);
        diag_emit!(&diag);
        calsc_diagnostics::DiagOutput::LocalAborted(diag)
    }};

    (delayed $prop: expr) => {{ calsc_diagnostics::DiagOutput::Delayed(calsc_diagnostics::diag!($prop)) }};
}
