use syn::parse::ParseStream;
use syn::{LitInt, LitStr, Token};

mod kw {
    syn::custom_keyword!(status);
    syn::custom_keyword!(title);
    syn::custom_keyword!(no_title);
}

#[derive(Default)]
pub(super) struct ParserState {
    pub(super) status: Option<LitInt>,
    pub(super) title: Option<Option<LitStr>>,
}

pub(super) fn parse(state: &mut ParserState, input: &mut ParseStream) -> Result<(), syn::Error> {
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
