use axum::extract::Request;
use axum::http::{HeaderMap, Method, Uri};

/// The incoming request, passed to every handler.
pub struct Context {
    request: Request,
}

impl Context {
    pub(crate) fn new(request: Request) -> Self {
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

    /// Gives up the context and returns the underlying request, including its body.
    pub fn into_request(self) -> Request {
        self.request
    }
}
