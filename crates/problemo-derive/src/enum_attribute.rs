#![expect(unused)]

use syn::Token;
use syn::parse::ParseStream;

#[derive(Default)]
pub(crate) struct EnumAttribute {
    /// Apply enum-wide default values.
    pub(crate) default: bool,
}

impl TryFrom<Option<&syn::Attribute>> for EnumAttribute {
    type Error = syn::Error;

    fn try_from(attribute: Option<&syn::Attribute>) -> Result<Self, Self::Error> {
        mod kw {
            syn::custom_keyword!(default);
        }

        let Some(attribute) = attribute else {
            return Ok(EnumAttribute::default());
        };

        let mut enum_attribute = EnumAttribute::default();
        attribute.parse_args_with(|mut input: ParseStream| {
            while !input.is_empty() {
                let lookahead = input.lookahead1();
                if lookahead.peek(kw::default) {
                    input.parse::<kw::default>()?;
                    enum_attribute.default = true;
                } else {
                    return Err(lookahead.error());
                }

                if input.peek(Token![,]) {
                    input.parse::<Token![,]>()?;
                } else {
                    break;
                }
            }
            Ok(())
        })?;

        Ok(enum_attribute)
    }
}
