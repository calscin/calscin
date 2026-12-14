//!
//! Procedural macros that are related / used with the compiler Diagnostic system.
//!

pub(crate) mod fields;
pub(crate) mod fmt;

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStreamV2;
use quote::quote;
use syn::{
    Attribute, Data, DeriveInput, Error as SynError, Expr, Ident, Lit, Meta, MetaList, Variant,
    parse, punctuated::Punctuated, spanned::Spanned, token::Comma,
};

use crate::diagnostics::{fields::FieldInfo, fmt::parse_formatted_message};

/// Handling & processing of the `Diagnostic` derive macro.
pub(crate) fn diagnostic_derive_macro(input: TokenStream) -> Result<TokenStream, SynError> {
    // Parse the input as a `#[derive(Diagnostic)]` macro
    let input = match parse::<DeriveInput>(input) {
        Ok(val) => val,
        Err(e) => return Err(e),
    };

    let name = input.ident.clone();

    // Variant glues
    let variant_glues: Vec<((TokenStreamV2, Option<TokenStreamV2>), Option<Ident>)> = match &input
        .data
    {
        Data::Struct(_) => vec![(diagnostic_variant_glue(&input, None)?, None)],
        Data::Enum(en) => {
            let mut glues: Vec<((TokenStreamV2, Option<TokenStreamV2>), Option<Ident>)> = vec![];

            for variant in &en.variants {
                glues.push((
                    diagnostic_variant_glue(&input, Some(variant))?,
                    Some(variant.ident.clone()),
                ));
            }

            glues
        }
        _ => return Err(SynError::new(input.span(), "Unions are not supported!")),
    };

    let func_body = if let Data::Struct(_) = &input.data {
        &variant_glues[0].0.0
    } else {
        let mut match_members: Vec<TokenStreamV2> = vec![];

        for ((glue, param_glue), ident) in variant_glues {
            let ident = ident.unwrap();

            let param_glue = if let Some(param_glue) = param_glue {
                param_glue
            } else {
                quote! {...}
            };

            match_members.push(quote! { Self::#ident{#param_glue} => { #glue }, });
        }

        &quote! {
            match self {
                #(#match_members)*
            }
        }
    };

    Ok(quote! {
        impl calsc_diagnostics::IntoDiagnostic for #name {
            #[track_caller]
            fn into_diag(&self) -> calsc_diagnostics::Diagnostic {
                #func_body
            }
        }
    }
    .into())
}

pub(crate) fn diagnostic_variant_glue(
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

    // head misc flags
    let mut hide_trace = false;
    let mut hide_trace_present = false; // Presence

    let mut aborts = false;
    let mut aborts_present = false; // Presence

    // head attributes

    let mut title: Option<TokenStreamV2> = None;

    // DiagnosticCode
    let mut code: Option<TokenStreamV2> = None;

    // DiagnosticMessage
    let mut messages: Vec<TokenStreamV2> = vec![];

    for attribute in attributes {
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

        if attribute.path().is_ident("code") {
            code = Some(parse_code_attribute(attribute)?);
        }

        if attribute.path().is_ident("message") {
            messages.push(parse_message_attribute(attribute, variant.is_none())?);
        }

        if attribute.path().is_ident("title") && title.is_none() {
            let name_value = attribute.meta.require_name_value()?;

            if let Expr::Lit(lit) = &name_value.value
                && let Lit::Str(str_lit) = &lit.lit
            {
                let fmt_str = parse_formatted_message(str_lit, variant.is_none())?;

                title = Some(fmt_str);
            } else {
                return Err(SynError::new(name_value.span(), "Required str lit"));
            }
        }
    }

    if code.is_none() {
        return Err(SynError::new(input.span(), "Missing `code` attribute"));
    }

    if title.is_none() {
        return Err(SynError::new(input.span(), "Missing `title` attribute"));
    }

    let field_info: Vec<FieldInfo> = FieldInfo::parse_from_fields(fields, true, variant.is_none())?;

    let mut field_match_glue: Option<TokenStreamV2> = None;

    if variant.is_some() {
        let mut glues = quote! {};

        for field in &field_info {
            let ident = &field.field;

            glues.extend(quote! { #ident, });
        }

        field_match_glue = Some(glues);
    }

    // Generate function body glue

    let message_glues: Vec<TokenStreamV2> = messages
        .into_iter()
        .map(|message| quote! { .message(#message) })
        .collect();

    let field_glues: Vec<TokenStreamV2> = field_info
        .into_iter()
        .map(|field| {
            let field_ident = tokenize_field(&field.field, variant);

            if field.primary_span {
                quote! { .primary_span(#field_ident.clone()) }
            } else if let Some(ctx_span) = field.ctx_span {
                quote! { .label_span(calsc_diagnostics::SpanWithLabel::new(#field_ident.clone(), #ctx_span)) }
            } else if field.child {
                quote! { .child(#field_ident.clone()) }
            } else {
                quote!{}
            }
        })
        .collect();

    let aborts_glue = if aborts {
        quote! { diag.forced_abort = true; }
    } else {
        quote! {}
    };

    let glue = quote! {
        let mut diag = calsc_diagnostics::Diagnostic::new(#code, #title) #(#message_glues)* #(#field_glues)*;
        #aborts_glue

        diag
    };

    Ok((glue, field_match_glue))
}

pub(crate) fn parse_code_attribute(attribute: &Attribute) -> Result<TokenStreamV2, SynError> {
    let mut code_id: Option<usize> = None;
    let mut category: Option<TokenStreamV2> = None;

    let nested = attribute.parse_args_with(Punctuated::<Meta, Comma>::parse_terminated)?;

    for meta in nested {
        match &meta {
            Meta::Path(path) if path.is_ident("hide") => {
                category = Some(quote! { calsc_diagnostics::Category::Hide })
            }

            Meta::List(list) if list.path.is_ident("category") => {
                if category.is_some() {
                    return Err(SynError::new(list.span(), "Duplicated category attribute"));
                }

                category = Some(parse_attribute_category_value(&list, false)?);
            }

            Meta::NameValue(nv)
                if nv.path.is_ident("id")
                    && let Expr::Lit(lit) = &nv.value
                    && let Lit::Int(int_lit) = &lit.lit =>
            {
                if code_id.is_some() {
                    return Err(SynError::new(
                        nv.span(),
                        "id attribute is already used earlier",
                    ));
                }

                // Parse as an usize
                code_id = Some(int_lit.base10_parse::<usize>()?);
            }

            _ => {
                return Err(SynError::new(
                    meta.span(),
                    "Syntax for code: `code(id = <id lit>, ?[category(<code category>)], ?[hide])`",
                ));
            }
        }
    }

    let code_id_token = if let Some(code_id) = code_id {
        quote! {Some(#code_id)}
    } else {
        quote! {None}
    };

    if category.is_none() {
        category = Some(quote! { calsc_diagnostics::Category::CategoryLess });
    }

    Ok(quote! {
        calsc_diagnostics::DiagnosticCode {
            code: #code_id_token,
            category: #category
        }
    })
}

pub(crate) fn parse_message_attribute(
    attribute: &Attribute,
    enforce_self: bool,
) -> Result<TokenStreamV2, SynError> {
    let mut message: Option<TokenStreamV2> = None;
    let mut category: Option<TokenStreamV2> = None;

    let nested = attribute.parse_args_with(Punctuated::<Meta, Comma>::parse_terminated)?;

    if nested.is_empty() {
        return Err(SynError::new(
            attribute.span(),
            "Expected `(<fmt str>, ?[category])`",
        ));
    }

    for meta in nested {
        match meta {
            Meta::NameValue(nv) if nv.path.is_ident("msg") && message.is_none() => {
                if let Expr::Lit(lit) = &nv.value
                    && let Lit::Str(str_lit) = &lit.lit
                {
                    let handled_str = parse_formatted_message(str_lit, enforce_self)?;

                    message = Some(handled_str);
                } else {
                    return Err(SynError::new(nv.span(), "Expected a string lit"));
                }
            }
            Meta::List(ml) if ml.path.is_ident("category") => {
                if category.is_some() {
                    return Err(SynError::new(ml.span(), "duplicated `category`"));
                }

                category = Some(parse_attribute_category_value(&ml, true)?);
            }
            _ => return Err(SynError::new(meta.span(), "Invalid meta")),
        }
    }

    if message.is_none() {
        return Err(SynError::new(
            attribute.span(),
            "No message even tho one is required!",
        ));
    }

    if category.is_none() {
        category = Some(quote! { calsc_diagnostics::Category::CategoryLess });
    }

    Ok(quote! {
        calsc_diagnostics::DiagnosticMessage(#message, #category)
    })
}

pub(crate) fn parse_attribute_category_value(
    list: &MetaList,
    encapsulated_hide: bool,
) -> Result<TokenStreamV2, SynError> {
    match list.path.get_ident() {
        Some(_) => {
            // We parse forms like `category()`
            let nested = list.parse_args_with(Punctuated::<Meta, Comma>::parse_terminated)?;
            if nested.len() != 1 {
                return Err(SynError::new(
                    nested.span(),
                    "Category must be written using strictly one inner identifier",
                ));
            }

            let nested_span_err = SynError::new(nested.span(), "Category must be an identifier");

            let Meta::Path(nested_path) = &nested[0] else {
                return Err(nested_span_err);
            };

            let Some(nested_ident) = nested_path.get_ident() else {
                return Err(nested_span_err);
            };

            match nested_ident {
                _ if nested_ident == "bug" => {
                    Ok(quote! { calsc_diagnostics::Category::Level(calsc_diagnostics::Level::Bug) })
                }
                _ if nested_ident == "error" => Ok(
                    quote! { calsc_diagnostics::Category::Level(calsc_diagnostics::Level::Error) },
                ),
                _ if nested_ident == "warning" => Ok(
                    quote! {calsc_diagnostics::Category::Level(calsc_diagnostics::Level::Warning) },
                ),
                _ if nested_ident == "info" => {
                    Ok(quote! {calsc_diagnostics::Category::Level(calsc_diagnostics::Level::Info) })
                }
                _ if encapsulated_hide && nested_ident == "hide" => {
                    Ok(quote! { calsc_diagnostics::Category::Hide })
                }
                _ => Err(SynError::new(
                    nested_ident.span(),
                    "Categories are defined by the following keywords: `hide, bug, error, warning, info`",
                )),
            }
        }
        None => Err(SynError::new(list.path.span(), "Not a valid ident")),
    }
}
