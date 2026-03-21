use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::LitInt;

/// Return pattern to deconstruct enum variant and ignore any fields.
pub(crate) fn variant_pattern(enum_ident: &syn::Ident, variant: &syn::Variant) -> TokenStream {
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
pub(crate) fn option_status(value: Option<&LitInt>) -> TokenStream {
    value
        .map(|value| {
            // SAFETY: This u16 -> http::StatusCode conversion is pre-validated.
            quote!(Some(::http::StatusCode::from_u16(#value).unwrap()))
        })
        .unwrap_or_else(|| quote!(None))
}

/// Return `TokenStream` that optionally wraps the inner value in a `Cow`.
pub(crate) fn option_cow(value: Option<impl ToTokens>) -> TokenStream {
    value
        .map(|value| quote!(Some(::std::borrow::Cow::Borrowed(#value))))
        .unwrap_or_else(|| quote!(None))
}
