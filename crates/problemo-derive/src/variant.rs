use proc_macro2::Span;
use syn::parse::ParseStream;
use syn::{LitInt, LitStr, Token};

use crate::enum_attribute::EnumAttribute;

use self::parse::parse;

mod parse;
mod validate;

pub(crate) struct Variant {
    pub(crate) node: syn::Variant,
    pub(crate) type_: Option<LitStr>,
    pub(crate) status: Option<LitInt>,
    pub(crate) title: Option<LitStr>,
    pub(crate) detail: Option<LitStr>,
    pub(crate) instance: Option<LitStr>,
}

impl Variant {
    fn new(node: syn::Variant) -> Self {
        Self { node, type_: None, status: None, title: None, detail: None, instance: None }
    }

    pub(crate) fn try_from_syn(
        node: syn::Variant,
        enum_attribute: &EnumAttribute,
    ) -> Result<Self, syn::Error> {
        let mut variant = Variant::new(node);

        let Some(attribute) =
            variant.node.attrs.iter().find(|&attr| attr.path().is_ident("problem")).cloned()
        else {
            return Ok(variant);
        };

        attribute.parse_args_with(|mut input: ParseStream| {
            while !input.is_empty() {
                parse(&mut variant, &mut input)?;
                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                } else {
                    break;
                }
            }
            Ok(())
        })?;

        // Apply defaults if `#[problem(default)]` was specified on the enum.
        if enum_attribute.default {
            let ident = variant.node.ident.to_string();
            if variant.type_.is_none() {
                variant.type_ = Some(LitStr::new(ident.as_str(), Span::call_site()));
            }
            if variant.title.is_none() {
                let title = titilize(&ident);
                variant.title = Some(LitStr::new(title.as_str(), Span::call_site()));
            }
        }

        variant.validate()?;
        Ok(variant)
    }
}

/// Converts a PascalCase identifier to a title case string.
fn titilize(ident: &str) -> String {
    let mut title = String::new();
    if ident.len() == 0 {
        return title;
    }

    let mut chars = ident.chars();
    title.push(chars.next().unwrap());

    for char in chars {
        if char.is_uppercase() {
            title.push(' ');
        }
        title.push(char);
    }

    title
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn titilization() {
        assert_eq!(titilize("SomeVariantNameInPascalCase"), "Some Variant Name In Pascal Case");
    }
}
