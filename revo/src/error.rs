use std::fmt;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::ValidationErrors;

/// `Result` with revo's [`Error`], for handlers that use `?`.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// An error a handler can return. It becomes a JSON error response.
#[derive(Debug)]
pub struct Error {
    status: StatusCode,
    message: String,
    errors: Option<ValidationErrors>,
}

impl Error {
    /// `422 Unprocessable Entity` listing what is wrong with each field.
    pub fn validation(errors: ValidationErrors) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            message: "The request is invalid.".to_owned(),
            errors: Some(errors),
        }
    }

    /// The HTTP status code of the response, e.g. `422`.
    pub fn status(&self) -> u16 {
        self.status.as_u16()
    }

    /// Field errors, if this is a validation error.
    pub fn validation_errors(&self) -> Option<&ValidationErrors> {
        self.errors.as_ref()
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

impl From<ValidationErrors> for Error {
    fn from(errors: ValidationErrors) -> Self {
        Self::validation(errors)
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let mut body = serde_json::json!({ "message": self.message });
        if let Some(errors) = self.errors {
            body["errors"] = serde_json::to_value(errors).unwrap_or_default();
        }
        (self.status, axum::Json(body)).into_response()
    }
}
