use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::LitInt;

use crate::Variant;

/// Return pattern to deconstruct enum variant and ignore any fields.
pub(crate) fn variant_pattern_ignore_all(
    enum_ident: &syn::Ident,
    variant: &syn::Variant,
) -> TokenStream {
    let variant_ident = &variant.ident;
    match &variant.fields {
        syn::Fields::Named(_) => quote! {
            #enum_ident::#variant_ident { .. }
        },
        syn::Fields::Unnamed(_) => quote! {
            #enum_ident::#variant_ident ( .. )
        },
        syn::Fields::Unit => quote! {
            #enum_ident::#variant_ident
        },
    }
}

/// Return pattern to deconstruct enum variant with the required fields.
pub(crate) fn variant_pattern(enum_ident: &syn::Ident, variant: &Variant) -> TokenStream {
    let variant_ident = &variant.node.ident;
    match &variant.node.fields {
        syn::Fields::Named(named) => {
            let fields: Vec<_> =
                named.named.iter().filter_map(|field| field.ident.clone()).collect();
            quote!(#enum_ident::#variant_ident { #(#fields),* })
        }
        syn::Fields::Unnamed(_) => unimplemented!(),
        syn::Fields::Unit => quote! {
            #enum_ident::#variant_ident
        },
    }
}

/// Return `TokenStream` that optionally converts the integer literal to
/// `StatusCode`.
pub(crate) fn option_status(value: Option<&LitInt>) -> TokenStream {
    option(value, |value| {
        // SAFETY: This u16 -> http::StatusCode conversion is pre-validated.
        quote!(Some(::http::StatusCode::from_u16(#value).unwrap()))
    })
}

/// Return `TokenStream` that optionally wraps the inner value in a `Cow`.
pub(crate) fn option_cow(value: Option<impl ToTokens>) -> TokenStream {
    option(value, |value| quote!(Some(::std::borrow::Cow::Borrowed(#value))))
}

/// Return `TokenStream` that tokenizes the given `Option`.
pub(crate) fn option<T: ToTokens>(
    value: Option<T>,
    f: impl FnOnce(T) -> TokenStream,
) -> TokenStream {
    value.map(|value| f(value)).unwrap_or_else(|| quote!(None))
}
