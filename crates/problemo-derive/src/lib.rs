extern crate proc_macro;

use quote::quote;
use syn::{ItemEnum, parse_macro_input};

use crate::codegen::{option_cow, option_status, variant_pattern};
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

    let (type_arms, (status_arms, title_arms)): (Vec<_>, (Vec<_>, Vec<_>)) = variants
        .iter()
        .map(|variant| {
            let variant_pattern = variant_pattern(ident, &variant.node);
            let type_ = option_cow(variant.type_.as_ref());
            let status = option_status(variant.status.as_ref());
            let title = option_cow(variant.title.as_ref());
            let type_arm = quote!(#variant_pattern => #type_);
            let status_arm = quote!(#variant_pattern => #status);
            let title_arm = quote!(#variant_pattern => #title);
            (type_arm, (status_arm, title_arm))
        })
        .unzip();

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
                ::problemo::Problem {
                    type_,
                    status,
                    title,
                    ..Default::default()
                }
            }
        }
    };

    output.into()
}
