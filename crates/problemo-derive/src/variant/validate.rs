use http::StatusCode;
use syn::LitInt;

use super::Variant;

impl Variant {
    pub(super) fn validate(&self) -> Result<(), syn::Error> {
        // Validate the u16 -> StatusCode conversion to ensure it won't fail at runtime.
        if let Some(status) = &self.status {
            if !validate_status(&status) {
                return Err(syn::Error::new(status.span(), "invalid `status`"));
            }
        }

        // We can only provide "simple" extensions for named struct variants,
        // since we need field names to map onto the produced JSON.
        if let Some(extensions) = &self.extensions {
            match self.node.fields {
                syn::Fields::Named(_) => {}
                _ => {
                    return Err(syn::Error::new_spanned(
                        extensions.node,
                        "only named struct variants can provide `extensions` in this format",
                    ));
                }
            }
        }

        Ok(())
    }
}

fn validate_status(status: &LitInt) -> bool {
    let Ok(status) = status.base10_parse() else {
        return false;
    };
    StatusCode::from_u16(status).is_ok()
}
