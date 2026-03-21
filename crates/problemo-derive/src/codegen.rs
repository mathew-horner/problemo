use proc_macro2::TokenStream;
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
pub(crate) fn fstring_arm(
    lit: &syn::LitStr,
    enum_ident: &syn::Ident,
    variant: &Variant,
) -> TokenStream {
    let pattern = variant_pattern(enum_ident, &variant);
    let format = match &variant.node.fields {
        syn::Fields::Named(_) | syn::Fields::Unit => quote!(format!(#lit)),
        syn::Fields::Unnamed(fields) => {
            let fstring = lit.value();
            let used_fields: Vec<_> = (0..fields.unnamed.len())
                .into_iter()
                .filter(|&idx| fstring_uses(&fstring, idx))
                .map(tuple_field_ident)
                .collect();

            quote!(format!(#lit, #(#used_fields),*))
        }
    };

    quote!(#pattern => {
        let mut fstring = #format;
        for (key, value) in ::problemo::globals() {
            fstring = fstring.replace(&format!("{{{key}}}"), value);
        }
        Some(std::borrow::Cow::Owned(fstring))
    })
}

/// Generate name for a tuple field at the given index.
fn tuple_field_ident(idx: usize) -> syn::Ident {
    syn::Ident::new(&format!("v{idx}"), proc_macro2::Span::call_site())
}

/// Is the given tuple index used in the fstring?
fn fstring_uses(fstring: &str, idx: usize) -> bool {
    fstring.contains(&format!("{{{idx}}}")) || fstring.contains(&format!("{{{idx}:?}}"))
}
