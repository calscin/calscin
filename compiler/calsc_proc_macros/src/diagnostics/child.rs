use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStreamV2;
use quote::quote;
use syn::{Data, DeriveInput, Error as SynError, Ident, Variant, parse, spanned::Spanned};

use crate::diagnostics::{
    fields::FieldInfo, parse_attribute_category_value, parse_message_attribute,
};

pub(crate) fn child_diagnostic_derive_macro(input: TokenStream) -> Result<TokenStream, SynError> {
    // Parse the input as a `#[derive(ChildDiagnostic)]`
    let input = parse::<DeriveInput>(input)?;

    let name = input.ident.clone();

    pub type VariantBody = TokenStreamV2;
    pub type VariantParamsGlue = Option<TokenStreamV2>;
    pub type Variant = ((VariantBody, VariantParamsGlue), Option<Ident>);

    let variant_glues: Vec<Variant> = match &input.data {
        Data::Struct(_) => vec![(child_diagnostic_variant_glue(&input, None)?, None)],
        Data::Enum(en) => {
            let mut glues = Vec::new();

            for variant in &en.variants {
                glues.push((
                    child_diagnostic_variant_glue(&input, Some(variant))?,
                    Some(variant.ident.clone()),
                ))
            }

            glues
        }
        _ => return Err(SynError::new(input.span(), "Unions are not supported!")),
    };

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let func_body = if let Data::Struct(_) = &input.data {
        &variant_glues[0].0.0
    } else {
        let mut match_members: Vec<TokenStreamV2> = vec![];

        for ((glue, parameter_glue), ident) in variant_glues {
            let ident = ident.unwrap();

            let param_glue = if let Some(param_glue) = parameter_glue {
                param_glue
            } else {
                quote! { ... }
            };

            match_members.push(quote! { Self::#ident{#param_glue} => { #glue },  });
        }

        &quote! {
            match self {
                #(#match_members)*
            }
        }
    };

    Ok(quote! {
        impl #impl_generics  calsc_diagnostics::IntoChildDiagnostic for #name #ty_generics #where_clause {
            fn into_child(&self) -> calsc_diagnostics::ChildDiagnostic {
                #func_body
            }
        }
    }
    .into())
}

pub(crate) fn child_diagnostic_variant_glue(
    input: &DeriveInput,
    variant: Option<&Variant>,
) -> Result<(TokenStreamV2, Option<TokenStreamV2>), SynError> {
    pub fn tokenize_field(field: &Ident, variant: Option<&Variant>) -> TokenStreamV2 {
        if variant.is_none() {
            quote! {self.#field}
        } else {
            quote! {#field}
        }
    }

    let attributes = if let Some(variant) = variant {
        &variant.attrs
    } else {
        &input.attrs
    };

    let fields = if let Some(variant) = variant {
        &variant.fields
    } else {
        let Data::Struct(stru) = &input.data else {
            panic!()
        };

        &stru.fields
    };

    // Category
    let mut category: Option<TokenStreamV2> = None;

    let mut messages: Vec<TokenStreamV2> = vec![];

    for attribute in attributes {
        if attribute.path().is_ident("message") {
            messages.push(parse_message_attribute(attribute, variant.is_none())?);
        } else if attribute.path().is_ident("category")
            && let list = attribute.meta.require_list()?
        {
            if category.is_some() {
                return Err(SynError::new(list.span(), "Duplicated `category`"));
            }

            category = Some(parse_attribute_category_value(list, true)?)
        }
    }

    if category.is_none() {
        category = Some(quote! {calsc_diagnostics::Category::CategoryLess});
    }

    let field_info: Vec<FieldInfo> =
        FieldInfo::parse_from_fields(fields, false, variant.is_none())?;

    let field_match_glue: Option<TokenStreamV2> = match variant {
        Some(_) => {
            let mut glues = quote! {};

            for field in &field_info {
                let ident = &field.field;

                glues.extend(quote! { #ident,  });
            }

            Some(glues)
        }

        None => None,
    };

    let message_glues: Vec<TokenStreamV2> = messages
        .into_iter()
        .map(|message| quote! { .message(#message) })
        .collect();

    let mut field_glues: TokenStreamV2 = quote! {};

    for field in field_info {
        let field_ident = tokenize_field(&field.field, variant);

        let glue = if field.primary_span {
            quote! { .primary_span(#field_ident.clone())}
        } else if let Some(ctx_span) = field.ctx_span {
            quote! { .label_span(calsc_diagnostics::SpanWithLabel::new(#field_ident.clone(), #ctx_span))}
        } else {
            quote! {}
        };

        field_glues.extend(glue);
    }

    let glue = quote! {
        let mut diag = calsc_diagnostics::ChildDiagnostic::new(#category) #(#message_glues)* #field_glues;

        diag
    };

    Ok((glue, field_match_glue))
}
