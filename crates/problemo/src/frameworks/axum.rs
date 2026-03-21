//! Support for Axum.

use axum::Json;
use axum::body::Body;
use axum::response::{IntoResponse, Response};

use crate::Problem;

impl IntoResponse for Problem {
    fn into_response(self) -> Response<Body> {
        (self.status, Json(self)).into_response()
    }
}
