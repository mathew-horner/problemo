use proc_macro2::Span;
use syn::parse::ParseStream;
use syn::{LitInt, LitStr, Token};

use crate::enum_attribute::EnumAttribute;

use self::extensions::Extensions;
use self::parse::parse;

mod extensions;
mod parse;
mod validate;

pub(crate) struct Variant {
    pub(crate) node: syn::Variant,
    pub(crate) type_: Option<LitStr>,
    pub(crate) status: Option<LitInt>,
    pub(crate) title: Option<LitStr>,
    pub(crate) detail: Option<LitStr>,
    pub(crate) instance: Option<LitStr>,
    pub(crate) extensions: Option<Extensions>,
}

impl Variant {
    fn new(node: syn::Variant) -> Self {
        Self {
            node,
            type_: None,
            status: None,
            title: None,
            detail: None,
            instance: None,
            extensions: None,
        }
    }

    pub(crate) fn try_from_syn(
        node: syn::Variant,
        enum_attribute: &EnumAttribute,
    ) -> Result<Self, syn::Error> {
        let mut variant = Variant::new(node);

        if let Some(attribute) =
            variant.node.attrs.iter().find(|&attr| attr.path().is_ident("problem")).cloned()
        {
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
            variant.validate()?;
        }

        // Apply defaults if `#[problem(default)]` was specified on the enum.
        if enum_attribute.default {
            if variant.type_.is_none() {
                let ident = variant.node.ident.to_string();
                variant.type_ = Some(LitStr::new(ident.as_str(), Span::call_site()));
            }
        }

        Ok(variant)
    }
}
