use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Error as SynError, LitStr};

pub fn parse_formatted_message(
    message: &LitStr,
    enforce_self: bool,
) -> Result<TokenStream, SynError> {
    let mut used_fields = vec![];
    let mut inside_starting_ind: Option<usize> = None;

    let value = message.value();

    for (ind, c) in value.as_bytes().iter().enumerate() {
        match c {
            b'{' => {
                if inside_starting_ind.is_some() {
                    return Err(SynError::new(message.span(), "Unclosed {"));
                }

                inside_starting_ind = Some(ind)
            }
            b'}' => {
                if inside_starting_ind.is_none() {
                    return Err(SynError::new(message.span(), "Unstarted }"));
                }

                used_fields.push(&value[inside_starting_ind.unwrap()..ind]);
                inside_starting_ind = None;
            }
            _ => {}
        }
    }

    if used_fields.is_empty() {
        return Ok(quote! {
            #value.to_string()
        });
    }

    let mut generated: Vec<TokenStream> = vec![];

    if enforce_self {
        for field in used_fields {
            let ident = format_ident!("{}", field);

            generated.push(quote! {
                #ident = self.#ident
            });
        }
    }

    Ok(quote! {
        format!(#value, #(#generated)*)
    })
}
