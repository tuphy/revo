use axum::extract::Request as HttpRequest;
use axum::http::{HeaderMap, Method, Uri};

use crate::{Error, Request, Validate};

/// The incoming request, passed to every handler.
pub struct Context {
    request: HttpRequest,
}

impl Context {
    pub(crate) fn new(request: HttpRequest) -> Self {
        Self { request }
    }

    pub fn method(&self) -> &Method {
        self.request.method()
    }

    pub fn uri(&self) -> &Uri {
        self.request.uri()
    }

    pub fn headers(&self) -> &HeaderMap {
        self.request.headers()
    }

    /// Reads `T` from the request and checks its validation rules.
    ///
    /// On failure, the error lists every problem at once and, returned from a
    /// handler with `?`, becomes a `422` JSON response.
    pub fn validate<T: Request + Validate>(&self) -> Result<T, Error> {
        let value = T::from_context(self)?;
        value.validate()?;
        Ok(value)
    }

    /// Gives up the context and returns the underlying request, including its body.
    pub fn into_request(self) -> HttpRequest {
        self.request
    }
}
