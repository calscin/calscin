//!
//! Collection of procedural macros used within the Calscin compiler.
//! These include things like diagnostic macros and more.
//!

pub(crate) mod fmt;

use proc_macro::TokenStream;

mod diagnostics;

#[proc_macro_derive(
    Diagnostic,
    attributes(
        // code related
        code,
        id,
        category,
        hide,

        // category
        bug,
        error,
        warning,
        info,

        aborts,
        hide_trace,
        title,

        // body
        primary_span,
        ctx_span,
        child
    )
)]
pub fn diagnostic_derive_macro(input: TokenStream) -> TokenStream {
    match diagnostics::diagnostic_derive_macro(input) {
        Ok(v) => v,
        Err(e) => e.into_compile_error().into(),
    }
}
