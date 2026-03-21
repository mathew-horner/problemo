use super::parse::kw;

pub(crate) struct Extensions {
    pub(crate) node: kw::extensions,
}

impl Extensions {
    pub(crate) fn new(node: kw::extensions) -> Self {
        Self { node }
    }
}
