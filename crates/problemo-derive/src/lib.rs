extern crate proc_macro;

use http::StatusCode;
use proc_macro::TokenStream;
use quote::quote;
use syn::parse::ParseStream;
use syn::{ItemEnum, LitInt, Token, parse_macro_input};

struct Variant {
    original: syn::Variant,
    status: u16,
}

impl TryFrom<syn::Variant> for Variant {
    type Error = syn::Error;

    fn try_from(node: syn::Variant) -> Result<Self, Self::Error> {
        mod kw {
            syn::custom_keyword!(status);
        }

        let Some(attribute) = node.attrs.iter().find(|&attr| attr.path().is_ident("problem"))
        else {
            return Err(syn::Error::new(node.ident.span(), "missing `problem` attribute"));
        };

        let mut status: Option<u16> = None;

        attribute.parse_args_with(|input: ParseStream| {
            let lookahead = input.lookahead1();
            if lookahead.peek(kw::status) {
                input.parse::<kw::status>()?;
                input.parse::<Token![=]>()?;
                let code: LitInt = input.parse()?;
                let code: u16 = code.base10_parse()?;
                status = Some(code)
            }
            Ok(())
        })?;

        let status =
            status.ok_or_else(|| syn::Error::new(node.ident.span(), "missing `status` field"))?;

        // Validate the u16 -> StatusCode conversion to ensure it won't fail at runtime.
        if let Err(_) = StatusCode::from_u16(status) {
            return Err(syn::Error::new(node.ident.span(), "invalid `status`"));
        }

        Ok(Variant { original: node, status })
    }
}

#[proc_macro_derive(Problem, attributes(problem))]
pub fn derive_problem(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as ItemEnum);
    let ident = &input.ident;
    let generics = &input.generics;

    let variants =
        match input.variants.into_iter().map(Variant::try_from).collect::<Result<Vec<_>, _>>() {
            Ok(variants) => variants,
            Err(error) => return error.to_compile_error().into(),
        };

    let status_arms: Vec<_> = variants
        .iter()
        .map(|variant| {
            let status = variant.status;
            let variant = &variant.original.ident;
            // SAFETY: This u16 -> http::StatusCode conversion is pre-validated.
            quote! { #variant => ::http::StatusCode::from_u16(#status).unwrap() }
        })
        .collect();

    let output = quote! {
        impl #generics From<#ident #generics> for ::problemo::Problem {
            fn from(custom: #ident) -> Self {
                let status = match custom {
                    #(#status_arms),*
                };

                ::problemo::Builder::new().status(status).build()
            }
        }
    };

    output.into()
}
