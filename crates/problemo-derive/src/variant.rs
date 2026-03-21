use syn::parse::ParseStream;
use syn::{LitInt, LitStr, Token};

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
}

impl TryFrom<syn::Variant> for Variant {
    type Error = syn::Error;

    fn try_from(node: syn::Variant) -> Result<Self, Self::Error> {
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

        variant.validate()?;
        Ok(variant)
    }
}
