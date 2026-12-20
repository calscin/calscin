//!
//! Definitions related to macros!
//!

macro_rules! diag {
    ($prop: tt) => {
        calsc_diagnostics::IntoDiagnostic::into_diag(&$prop);
    };
}

macro_rules! emit {
    (global $prop: tt) => {{
        diag_emit!(diag!($prop));
        calsc_diagnostics::DiagOutput::GlobalAborted
    }};

    (local $prop: tt) => {{
	let diag = diag!($prop);
	diag_emit!(&diag);
	calsc_diagnostics::DiagOutput::LocalAborted(diag)
    }};

    (delayed $prop: tt) => {{
	calsc_diagnostics::DiagOutput::Delayed(diag!($prop));
    }}
}
