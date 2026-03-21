extern crate proc_macro;

use http::StatusCode;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::parse::ParseStream;
use syn::{ItemEnum, LitInt, LitStr, Token, parse_macro_input};

struct Variant {
    node: syn::Variant,
    status: Option<LitInt>,
    title: Option<TokenStream>,
}

impl Variant {
    fn new(node: syn::Variant) -> Self {
        Self { node, status: None, title: None }
    }
}

impl TryFrom<syn::Variant> for Variant {
    type Error = syn::Error;

    fn try_from(node: syn::Variant) -> Result<Self, Self::Error> {
        let mut variant = Variant::new(node);

        let Some(attribute) =
            variant.node.attrs.iter().find(|&attr| attr.path().is_ident("problem"))
        else {
            return Ok(variant);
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

        // Validate the u16 -> StatusCode conversion to ensure it won't fail at runtime.
        if let Some(status) = &state.status {
            if !validate_status(&status) {
                return Err(syn::Error::new(variant.node.ident.span(), "invalid `status`"));
            }
        }
        variant.status = state.status;

        let title = match state.title {
            Some(Some(title)) => Some(title.into_token_stream()),
            Some(None) => None,
            None => Some(variant.node.ident.to_token_stream()),
        };
        variant.title = title;

        Ok(variant)
    }
}

fn validate_status(status: &LitInt) -> bool {
    let Ok(status) = status.base10_parse() else {
        return false;
    };
    StatusCode::from_u16(status).is_ok()
}

mod kw {
    syn::custom_keyword!(status);
    syn::custom_keyword!(title);
    syn::custom_keyword!(no_title);
}

#[derive(Default)]
struct ParserState {
    status: Option<LitInt>,
    title: Option<Option<LitStr>>,
}

fn parse(state: &mut ParserState, input: &mut ParseStream) -> Result<(), syn::Error> {
    let lookahead = input.lookahead1();
    if lookahead.peek(kw::status) {
        let status = parse_status(state, input)?;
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

fn parse_status(state: &ParserState, input: &mut ParseStream) -> Result<LitInt, syn::Error> {
    let keyword = input.parse::<kw::status>()?;
    input.parse::<Token![=]>()?;
    let status: LitInt = input.parse()?;

    if state.status.is_some() {
        return Err(syn::Error::new_spanned(keyword, "duplicate `status` field"));
    }

    Ok(status)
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
fn variant_pattern(enum_ident: &syn::Ident, variant: &syn::Variant) -> TokenStream {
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

/// Return `TokenStream` that optionally converts the integer literal to
/// `StatusCode`.
fn option_status(value: Option<&LitInt>) -> TokenStream {
    value
        .map(|value| {
            // SAFETY: This u16 -> http::StatusCode conversion is pre-validated.
            quote!(Some(::http::StatusCode::from_u16(#value).unwrap()))
        })
        .unwrap_or_else(|| quote!(None))
}

/// Return `TokenStream` that optionally wraps the inner value in a `Cow`.
fn option_cow(value: Option<impl ToTokens>) -> TokenStream {
    value
        .map(|value| quote!(Some(::std::borrow::Cow::Borrowed(#value))))
        .unwrap_or_else(|| quote!(None))
}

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

    let (status_arms, title_arms): (Vec<_>, Vec<_>) = variants
        .iter()
        .map(|variant| {
            let status = option_status(variant.status.as_ref());
            let title = option_cow(variant.title.as_ref());
            let variant_pattern = variant_pattern(ident, &variant.node);
            (quote! { #variant_pattern => #status }, quote! { #variant_pattern => #title })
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
                    status,
                    title,
                    ..Default::default()
                }
            }
        }
    };

    output.into()
}
