use http::StatusCode;
use syn::LitInt;

use super::Variant;

impl Variant {
    pub(super) fn validate(&self) -> Result<(), syn::Error> {
        // Validate the u16 -> StatusCode conversion to ensure it won't fail at runtime.
        if let Some(status) = &self.status {
            if !validate_status(&status) {
                return Err(syn::Error::new(self.node.ident.span(), "invalid `status`"));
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
