use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::parse::ParseStream;
use syn::{LitInt, Token};

use self::parse::{ParserState, parse};

mod parse;
mod validate;

pub(crate) struct Variant {
    pub(crate) node: syn::Variant,
    pub(crate) status: Option<LitInt>,
    pub(crate) title: Option<TokenStream>,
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

        variant.status = state.status;
        variant.title = match state.title {
            Some(Some(title)) => Some(title.into_token_stream()),
            _ => None,
        };

        variant.validate()?;
        Ok(variant)
    }
}
