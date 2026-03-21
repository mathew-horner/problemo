extern crate proc_macro;

use quote::quote;
use syn::{ItemEnum, parse_macro_input};

use crate::codegen::{option_cow, option_status, variant_pattern, variant_pattern_ignore_all};
use crate::variant::Variant;

mod codegen;
mod variant;

#[proc_macro_derive(Problem, attributes(problem))]
pub fn derive_problem(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as ItemEnum);
    let ident = &input.ident;
    let generics = &input.generics;

    let variants =
        match input.variants.into_iter().map(Variant::try_from).collect::<Result<Vec<_>, _>>() {
            Ok(variants) => variants,
            Err(error) => return error.to_compile_error().into(),
        };

    let mut type_arms = Vec::new();
    let mut status_arms = Vec::new();
    let mut title_arms = Vec::new();
    let mut detail_arms = Vec::new();
    let mut instance_arms = Vec::new();

    for variant in variants {
        let variant_pattern_ignore_all = variant_pattern_ignore_all(ident, &variant.node);
        let type_ = option_cow(variant.type_.as_ref());
        let status = option_status(variant.status.as_ref());
        let title = option_cow(variant.title.as_ref());

        let variant_pattern = variant_pattern(ident, &variant);
        let detail = codegen::option(variant.detail.as_ref(), |value| {
            quote! {{
                let mut detail = format!(#value);
                for (key, value) in ::problemo::globals() {
                    detail = detail.replace(&format!("{{{key}}}"), value);
                }
                Some(std::borrow::Cow::Owned(detail))
            }}
        });

        let instance = codegen::option(variant.instance.as_ref(), |value| {
            quote! {{
                let mut instance = format!(#value);
                for (key, value) in ::problemo::globals() {
                    instance = instance.replace(&format!("{{{key}}}"), value);
                }
                Some(std::borrow::Cow::Owned(instance))
            }}
        });

        type_arms.push(quote!(#variant_pattern_ignore_all => #type_));
        status_arms.push(quote!(#variant_pattern_ignore_all => #status));
        title_arms.push(quote!(#variant_pattern_ignore_all => #title));
        detail_arms.push(quote!(#variant_pattern => #detail));
        instance_arms.push(quote!(#variant_pattern => #instance));
    }

    let output = quote! {
        impl #generics From<#ident #generics> for ::problemo::Problem {
            fn from(custom: #ident) -> Self {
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
                ::problemo::Problem {
                    type_,
                    status,
                    title,
                    detail,
                    instance,
                    ..Default::default()
                }
            }
        }
    };

    output.into()
}
