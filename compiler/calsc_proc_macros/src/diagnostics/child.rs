use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStreamV2;
use syn::{DeriveInput, Error as SynError, parse};

pub(crate) fn child_diagnostic_derive_macro(input: TokenStream) -> Result<TokenStream, SynError> {
    // Parse the input as a `#[derive(ChildDiagnostic)]`
    let input = parse::<DeriveInput>(input)?;

    let name = input.ident.clone();

    todo!("Add glue")
}
