use proc_macro2::{Span, TokenStream};
use quote::quote;

use crate::Variant;

/// Pattern to deconstruct enum variant and ignore any fields.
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

/// Pattern to deconstruct enum variant with all fields.
fn variant_pattern(enum_ident: &syn::Ident, variant: &Variant) -> TokenStream {
    let variant_ident = &variant.node.ident;
    match &variant.node.fields {
        syn::Fields::Named(named) => {
            let fields: Vec<_> =
                named.named.iter().filter_map(|field| field.ident.clone()).collect();
            quote!(#enum_ident::#variant_ident { #(#fields),* })
        }
        syn::Fields::Unnamed(unnamed) => {
            let fields: Vec<_> =
                unnamed.unnamed.iter().enumerate().map(|(idx, _)| tuple_field_ident(idx)).collect();
            quote!(#enum_ident::#variant_ident(#(#fields),*))
        }
        syn::Fields::Unit => quote! {
            #enum_ident::#variant_ident
        },
    }
}

/// Match arm for the format string fields: type, title, detail, instance.
pub(crate) fn format_string_arm(
    lit: &syn::LitStr,
    enum_ident: &syn::Ident,
    variant: &Variant,
) -> TokenStream {
    let pattern = variant_pattern(enum_ident, &variant);
    let format = match &variant.node.fields {
        syn::Fields::Named(_) | syn::Fields::Unit => quote!(format!(#lit)),
        syn::Fields::Unnamed(fields) => {
            let format_string = lit.value();
            let used_fields: Vec<_> = (0..fields.unnamed.len())
                .into_iter()
                .filter(|&idx| format_string_uses(&format_string, idx))
                .map(tuple_field_ident)
                .collect();

            quote!(format!(#lit, #(#used_fields),*))
        }
    };

    quote!(#pattern => {
        let mut format_string = #format;
        for (key, value) in ::problemo::globals() {
            format_string = format_string.replace(&format!("{{{key}}}"), value);
        }
        Some(std::borrow::Cow::Owned(format_string))
    })
}

/// Generate name for a tuple field at the given index.
fn tuple_field_ident(idx: usize) -> syn::Ident {
    syn::Ident::new(&format!("v{idx}"), Span::call_site())
}

/// Is the given tuple index used in the format string?
fn format_string_uses(format_string: &str, idx: usize) -> bool {
    format_string.contains(&format!("{{{idx}}}")) || format_string.contains(&format!("{{{idx}:?}}"))
}
