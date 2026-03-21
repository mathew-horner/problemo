use syn::parse::ParseStream;
use syn::{LitInt, LitStr, Token};

use super::Variant;
use super::extensions::Extensions;

pub(super) mod kw {
    syn::custom_keyword!(type_);
    syn::custom_keyword!(status);
    syn::custom_keyword!(title);
    syn::custom_keyword!(detail);
    syn::custom_keyword!(instance);
    syn::custom_keyword!(extensions);
}

pub(super) fn parse(state: &mut Variant, input: &mut ParseStream) -> Result<(), syn::Error> {
    let lookahead = input.lookahead1();
    if lookahead.peek(kw::type_) {
        let type_ = parse_type(state, input)?;
        state.type_ = Some(type_);
    } else if lookahead.peek(kw::status) {
        let status = parse_status(state, input)?;
        state.status = Some(status);
    } else if lookahead.peek(kw::title) {
        let title = parse_title(state, input)?;
        state.title = Some(title);
    } else if lookahead.peek(kw::detail) {
        let detail = parse_detail(state, input)?;
        state.detail = Some(detail);
    } else if lookahead.peek(kw::instance) {
        let instance = parse_instance(state, input)?;
        state.instance = Some(instance);
    } else if lookahead.peek(kw::extensions) {
        let extensions = parse_extensions(state, input)?;
        state.extensions = Some(extensions);
    } else {
        return Err(lookahead.error());
    }
    Ok(())
}

fn parse_type(state: &Variant, input: &mut ParseStream) -> Result<LitStr, syn::Error> {
    let keyword = input.parse::<kw::type_>()?;
    input.parse::<Token![=]>()?;
    let type_: LitStr = input.parse()?;

    if state.type_.is_some() {
        return Err(syn::Error::new_spanned(keyword, "duplicate `type_` field"));
    }

    Ok(type_)
}

fn parse_status(state: &Variant, input: &mut ParseStream) -> Result<LitInt, syn::Error> {
    let keyword = input.parse::<kw::status>()?;
    input.parse::<Token![=]>()?;
    let status: LitInt = input.parse()?;

    if state.status.is_some() {
        return Err(syn::Error::new_spanned(keyword, "duplicate `status` field"));
    }

    Ok(status)
}

fn parse_title(state: &Variant, input: &mut ParseStream) -> Result<LitStr, syn::Error> {
    let keyword = input.parse::<kw::title>()?;
    input.parse::<Token![=]>()?;
    let title: LitStr = input.parse()?;

    if state.title.is_some() {
        return Err(syn::Error::new_spanned(keyword, "duplicate `title` field"));
    }

    Ok(title)
}

fn parse_detail(state: &Variant, input: &mut ParseStream) -> Result<LitStr, syn::Error> {
    let keyword = input.parse::<kw::detail>()?;
    input.parse::<Token![=]>()?;
    let detail: LitStr = input.parse()?;

    if state.detail.is_some() {
        return Err(syn::Error::new_spanned(keyword, "duplicate `detail` field"));
    }

    Ok(detail)
}

fn parse_instance(state: &Variant, input: &mut ParseStream) -> Result<LitStr, syn::Error> {
    let keyword = input.parse::<kw::instance>()?;
    input.parse::<Token![=]>()?;
    let instance: LitStr = input.parse()?;

    if state.instance.is_some() {
        return Err(syn::Error::new_spanned(keyword, "duplicate `instance` field"));
    }

    Ok(instance)
}

fn parse_extensions(state: &Variant, input: &mut ParseStream) -> Result<Extensions, syn::Error> {
    let keyword = input.parse::<kw::extensions>()?;
    let mut extensions = Extensions::new(keyword);

    if state.extensions.is_some() {
        return Err(syn::Error::new_spanned(keyword, "duplicate `extensions` field"));
    }

    Ok(extensions)
}
