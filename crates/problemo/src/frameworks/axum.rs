//! Support for Axum.

use axum::Json;
use axum::body::Body;
use axum::response::{IntoResponse, Response};
use http::StatusCode;

use crate::Problem;

impl IntoResponse for Problem {
    fn into_response(self) -> Response<Body> {
        let status = self.status.unwrap_or(StatusCode::OK);
        (status, Json(self)).into_response()
    }
}
