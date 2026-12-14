use proc_macro2::TokenStream as TokenStreamV2;
use syn::{Data, Error as SynError, Field, Fields, Ident, Lit, parse::Parse, spanned::Spanned};

use crate::diagnostics::fmt::parse_formatted_message;

#[derive(Debug)]
pub struct FieldInfo {
    pub field: Ident,
    pub primary_span: bool,
    pub ctx_span: Option<TokenStreamV2>,
    pub child: bool,
}

#[derive(Debug)]
pub struct TypeFieldInfo {
    pub fields: Vec<FieldInfo>,
    pub variant_ident: Option<Ident>, // None is a struct
}

impl FieldInfo {
    pub fn parse_from_field(
        field: &Field,
        allow_children: bool,
        enforce_self: bool,
    ) -> Result<FieldInfo, SynError> {
        let Some(ident) = &field.ident else {
            return Err(SynError::new(
                field.span(),
                "Unnamed fields aren't currently supported!",
            ));
        };

        let mut primary_span = false;
        let mut context_span: Option<TokenStreamV2> = None;
        let mut child = false;

        for attribute in &field.attrs {
            match attribute {
                _ if attribute.meta.require_path_only()?.is_ident("primary_span")
                    && !primary_span
                    && context_span.is_none() =>
                {
                    primary_span = true;
                }

                _ if attribute.path().is_ident("ctx_span")
                    && !primary_span
                    && context_span.is_none() =>
                {
                    let inner_lit = attribute.parse_args_with(Lit::parse)?;

                    if let Lit::Str(str_lit) = &inner_lit {
                        context_span = Some(parse_formatted_message(str_lit, enforce_self)?)
                    } else {
                        return Err(SynError::new(inner_lit.span(), "Expected str lit"));
                    }
                }

                _ if attribute.meta.require_path_only()?.is_ident("child")
                    && allow_children
                    && !child =>
                {
                    child = true;
                }

                _ => return Err(SynError::new(attribute.span(), "Unexpected attribute")),
            }
        }

        Ok(FieldInfo {
            field: ident.clone(),
            primary_span,
            ctx_span: context_span,
            child,
        })
    }

    pub fn parse_from_fields(
        fields: &Fields,
        allow_children: bool,
        enforce_self: bool,
    ) -> Result<Vec<FieldInfo>, SynError> {
        let Fields::Named(named) = fields else {
            return Err(SynError::new(
                fields.span(),
                "Only named fields are supported right now",
            ));
        };

        let mut field_info = Vec::with_capacity(named.named.len());

        for field in &named.named {
            field_info.push(FieldInfo::parse_from_field(
                field,
                allow_children,
                enforce_self,
            )?);
        }

        Ok(field_info)
    }

    pub fn parse_from_data(
        data: &Data,
        allow_children: bool,
        enforce_self: bool,
    ) -> Result<Vec<TypeFieldInfo>, SynError> {
        match data {
            Data::Struct(s) => Ok(vec![TypeFieldInfo {
                variant_ident: None,
                fields: FieldInfo::parse_from_fields(&s.fields, allow_children, enforce_self)?,
            }]),
            Data::Enum(e) => {
                let mut variants: Vec<TypeFieldInfo> = vec![];

                for variant in &e.variants {
                    variants.push(TypeFieldInfo {
                        fields: FieldInfo::parse_from_fields(
                            &variant.fields,
                            allow_children,
                            enforce_self,
                        )?,
                        variant_ident: Some(variant.ident.clone()),
                    })
                }

                Ok(variants)
            }
            Data::Union(u) => Err(SynError::new(
                u.union_token.span,
                "Unions are not supported!",
            )),
        }
    }
}
