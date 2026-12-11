//!
//! Procedural macros that are related / used with the compiler Diagnostic system.
//!

use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, Error as SynError, parse, spanned::Spanned};

/// Handling & processing of the `Diagnostic` derive macro.
pub(crate) fn diagnostic_derive_macro(input: TokenStream) -> Result<TokenStream, SynError> {
    // Parse the input as a `#[derive(Diagnostic)]` macro
    let input = match parse::<DeriveInput>(input) {
        Ok(val) => val,
        Err(e) => return Err(e),
    };

    // head misc flags
    let mut hide_trace = false;
    let mut hide_trace_present = false; // Presence

    let mut aborts = false;
    let mut aborts_present = false; // Presence

    for attribute in &input.attrs {
        if attribute.path().is_ident("hide_trace") {
            if hide_trace_present {
                return Err(SynError::new(
                    attribute.path().span(),
                    "The `hide_trace` attribute is duplicated",
                ));
            }

            hide_trace_present = true;
            hide_trace = true;

            continue;
        }

        if attribute.path().is_ident("aborts") {
            if aborts_present {
                return Err(SynError::new(
                    attribute.path().span(),
                    "The `aborts` attribute is duplicated",
                ));
            }

            aborts_present = true;
            aborts = true;

            continue;
        }
    }

    Ok(quote! {}.into())
}
