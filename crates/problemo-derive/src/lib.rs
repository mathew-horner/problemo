extern crate proc_macro;

use quote::quote;
use syn::{ItemEnum, parse_macro_input};

use crate::codegen::variant_pattern_ignore_all;
use crate::enum_attribute::EnumAttribute;
use crate::variant::Variant;

mod codegen;
mod enum_attribute;
mod variant;

#[proc_macro_derive(Problem, attributes(problem))]
pub fn derive_problem(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as ItemEnum);
    let enum_ident = &input.ident;
    let generics = &input.generics;

    let enum_attribute = input.attrs.iter().find(|attr| attr.path().is_ident("problem"));
    let enum_attribute = match EnumAttribute::try_from(enum_attribute) {
        Ok(attribute) => attribute,
        Err(error) => return error.to_compile_error().into(),
    };

    let variants = match input
        .variants
        .into_iter()
        .map(|variant| Variant::try_from_syn(variant, &enum_attribute))
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(variants) => variants,
        Err(error) => return error.to_compile_error().into(),
    };

    let mut type_arms = Vec::new();
    let mut status_arms = Vec::new();
    let mut title_arms = Vec::new();
    let mut detail_arms = Vec::new();
    let mut instance_arms = Vec::new();
    let mut extensions_arms = Vec::new();

    for variant in variants {
        let variant_pattern_ignore_all = variant_pattern_ignore_all(enum_ident, &variant.node);
        let format_string_arm = |format_string: Option<&syn::LitStr>| {
            format_string
                .map(|format_string| {
                    codegen::format_string_arm(format_string, enum_ident, &variant)
                })
                .unwrap_or_else(|| quote!(#variant_pattern_ignore_all => None))
        };

        let status_arm = variant
            .status
            .as_ref()
            .map(|status| quote!(#variant_pattern_ignore_all => ::http::StatusCode::from_u16(#status).unwrap()))
            .unwrap_or_else(|| quote!(#variant_pattern_ignore_all => ::http::StatusCode::BAD_REQUEST));

        // NOCHECKIN: placeholder
        let extensions_arm =
            quote!(#variant_pattern_ignore_all => ::problemo::serde_json::json!({"foo": "bar"}));

        status_arms.push(status_arm);
        type_arms.push(format_string_arm(variant.type_.as_ref()));
        title_arms.push(format_string_arm(variant.title.as_ref()));
        detail_arms.push(format_string_arm(variant.detail.as_ref()));
        instance_arms.push(format_string_arm(variant.instance.as_ref()));
        extensions_arms.push(extensions_arm);
    }

    let output = quote! {
        impl #generics From<#enum_ident #generics> for ::problemo::Problem {
            fn from(custom: #enum_ident) -> Self {
                let type_ = match &custom {
                    #(#type_arms),*
                };
                let status = match &custom {
                    #(#status_arms),*
                };
                let title = match &custom {
                    #(#title_arms),*
                };
                let detail = match &custom {
                    #(#detail_arms),*
                };
                let instance = match &custom {
                    #(#instance_arms),*
                };
                let extensions = match &custom {
                    #(#extensions_arms),*
                };
                ::problemo::Problem {
                    type_,
                    status,
                    title,
                    detail,
                    instance,
                    extensions,
                }
            }
        }
    };

    output.into()
}
