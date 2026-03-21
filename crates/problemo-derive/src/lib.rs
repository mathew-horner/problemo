extern crate proc_macro;

use http::StatusCode;
use proc_macro::TokenStream;
use quote::quote;
use syn::parse::ParseStream;
use syn::{ItemEnum, LitInt, LitStr, Token, parse_macro_input};

struct Variant {
    original: syn::Variant,
    status: u16,
    title: proc_macro2::TokenStream,
}

impl TryFrom<syn::Variant> for Variant {
    type Error = syn::Error;

    fn try_from(node: syn::Variant) -> Result<Self, Self::Error> {
        let Some(attribute) = node.attrs.iter().find(|&attr| attr.path().is_ident("problem"))
        else {
            return Err(syn::Error::new(node.ident.span(), "missing `problem` attribute"));
        };

        let mut state = ParserState::default();

        attribute.parse_args_with(|mut input: ParseStream| {
            while !input.is_empty() {
                parse(&mut state, &mut input)?;
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                } else {
                    break;
                }
            }
            Ok(())
        })?;

        let status = state
            .status
            .ok_or_else(|| syn::Error::new(node.ident.span(), "missing `status` field"))?;

        // Validate the u16 -> StatusCode conversion to ensure it won't fail at runtime.
        if let Err(_) = StatusCode::from_u16(status) {
            return Err(syn::Error::new(node.ident.span(), "invalid `status`"));
        }

        let title = match state.title {
            Some(Some(title)) => quote! { Some(::std::borrow::Cow::Borrowed(#title)) },
            Some(None) => quote! { None },
            None => {
                let ident = &node.ident;
                quote! { Some(::std::borrow::Cow::Borrowed(stringify!(#ident))) }
            }
        };

        Ok(Variant { original: node, status, title })
    }
}

mod kw {
    syn::custom_keyword!(status);
    syn::custom_keyword!(title);
    syn::custom_keyword!(no_title);
}

#[derive(Default)]
struct ParserState {
    status: Option<u16>,
    title: Option<Option<LitStr>>,
}

fn parse(state: &mut ParserState, input: &mut ParseStream) -> Result<(), syn::Error> {
    let lookahead = input.lookahead1();
    if lookahead.peek(kw::status) {
        let status = parse_status(input)?;
        state.status = Some(status);
    } else if lookahead.peek(kw::title) {
        let title = parse_title(state, input)?;
        state.title = Some(Some(title));
    } else if lookahead.peek(kw::no_title) {
        parse_no_title(state, input)?;
        state.title = Some(None);
    } else {
        return Err(lookahead.error());
    }
    Ok(())
}

fn parse_status(input: &mut ParseStream) -> Result<u16, syn::Error> {
    input.parse::<kw::status>()?;
    input.parse::<Token![=]>()?;
    let status: LitInt = input.parse()?;
    status.base10_parse()
}

fn parse_title(state: &ParserState, input: &mut ParseStream) -> Result<LitStr, syn::Error> {
    let keyword = input.parse::<kw::title>()?;
    input.parse::<Token![=]>()?;
    let title: LitStr = input.parse()?;

    match &state.title {
        Some(Some(_)) => {
            return Err(syn::Error::new_spanned(keyword, "duplicate `title` field"));
        }
        Some(None) => {
            return Err(syn::Error::new_spanned(keyword, "`no_title` already specified"));
        }
        _ => {}
    };

    Ok(title)
}

fn parse_no_title(state: &ParserState, input: &mut ParseStream) -> Result<(), syn::Error> {
    let keyword = input.parse::<kw::no_title>()?;
    match &state.title {
        Some(Some(_)) => Err(syn::Error::new_spanned(keyword, "`title` already specified")),
        Some(None) => Err(syn::Error::new_spanned(keyword, "duplicate `no_title` field")),
        _ => Ok(()),
    }
}

/// Return pattern to deconstruct enum variant and ignore any fields.
fn variant_pattern(enum_ident: &syn::Ident, variant: &syn::Variant) -> proc_macro2::TokenStream {
    let variant_ident = &variant.ident;
    match &variant.fields {
        syn::Fields::Named(_) => quote! {
            #enum_ident::#variant_ident { .. }
        },
        syn::Fields::Unnamed(_) => quote! {
            #enum_ident::#variant_ident ( .. )
        },
        syn::Fields::Unit => quote! {
            #enum_ident::variant_ident
        },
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

    let (status_arms, title_arms): (Vec<_>, Vec<_>) = variants
        .iter()
        .map(|variant| {
            let status = variant.status;
            let title = &variant.title;
            let variant_pattern = variant_pattern(ident, &variant.original);
            (
                // SAFETY: This u16 -> http::StatusCode conversion is pre-validated.
                quote! { #variant_pattern => ::http::StatusCode::from_u16(#status).unwrap() },
                quote! { #variant_pattern => #title },
            )
        })
        .unzip();

    let output = quote! {
        impl #generics From<#ident #generics> for ::problemo::Problem {
            fn from(custom: #ident) -> Self {
                let status = match &custom {
                    #(#status_arms),*
                };
                let title = match &custom {
                    #(#title_arms),*
                };
                ::problemo::Problem {
                    status: Some(status),
                    title,
                    ..Default::default()
                }
            }
        }
    };

    output.into()
}
