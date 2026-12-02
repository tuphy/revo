use std::collections::BTreeMap;

use serde::Serialize;

use crate::Context;

/// A type built from parts of a request, such as query parameters or headers.
///
/// Implement it with `#[derive(Request)]` and read it with [`Context::validate`].
///
/// ```ignore
/// #[derive(Request)]
/// struct Search {
///     #[request(from = Query)]
///     q: String,
///     #[request(from = Query, default = "1")]
///     page: u32,
///     #[request(from = Header, name = "x-api-key")]
///     api_key: Option<String>,
/// }
/// ```
///
/// Field options:
/// - `from`: where the value comes from: `Query` or `Header`.
/// - `name`: the query parameter or header name. Defaults to the field name;
///   for headers, underscores become dashes (`api_key` → `api-key`).
/// - `default`: used when the value is missing.
///
/// A field is required unless it is an `Option` or has a `default`.
/// Its type can be anything that implements [`FromStr`](std::str::FromStr).
pub trait Request: Sized {
    fn from_context(ctx: &Context) -> Result<Self, ValidationErrors>;
}

/// Rules a value must meet. Implement it with `#[derive(Validate)]`.
///
/// ```ignore
/// #[derive(Validate)]
/// struct Signup {
///     #[validate(min = 3, max = 50)]
///     name: String,
///     #[validate(min = 18)]
///     age: u32,
/// }
/// ```
///
/// Rules:
/// - `min`, `max`: for strings, the number of characters; for `Vec`s, the number
///   of items; for numbers, the value itself. Both ends are inclusive.
///   An `Option` that is `None` passes.
pub trait Validate {
    fn validate(&self) -> Result<(), ValidationErrors>;
}

/// Error messages grouped by field name.
///
/// Serializes as `{"name": ["must be at least 3 characters"]}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ValidationErrors(BTreeMap<String, Vec<String>>);

impl ValidationErrors {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, field: impl Into<String>, message: impl Into<String>) {
        self.0.entry(field.into()).or_default().push(message.into());
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The messages for one field.
    pub fn field(&self, field: &str) -> &[String] {
        self.0.get(field).map_or(&[], Vec::as_slice)
    }

    /// `Ok(())` if there are no errors, `Err(self)` otherwise.
    pub fn into_result(self) -> Result<(), Self> {
        if self.is_empty() { Ok(()) } else { Err(self) }
    }
}

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::extract::Request as HttpRequest;

    use crate::{Context, Request, Validate};

    #[derive(Debug, Request, Validate)]
    struct Search {
        #[request(from = Query)]
        #[validate(min = 1)]
        q: String,
        #[request(from = Query, default = 1)]
        #[validate(min = 1, max = 100)]
        page: u32,
        #[request(from = Query)]
        #[validate(max = 5)]
        tag: Option<String>,
        #[request(from = Header, name = "x-api-key")]
        api_key: String,
        #[request(from = Header)]
        user_agent: Option<String>,
    }

    fn ctx(uri: &str, headers: &[(&str, &str)]) -> Context {
        let mut builder = HttpRequest::builder().uri(uri);
        for (name, value) in headers {
            builder = builder.header(*name, *value);
        }
        Context::new(builder.body(Body::empty()).unwrap())
    }

    #[test]
    fn reads_values_defaults_and_options() {
        let search: Search = ctx("/?q=rust%20web", &[("x-api-key", "k"), ("user-agent", "curl")])
            .validate()
            .unwrap();
        assert_eq!(search.q, "rust web");
        assert_eq!(search.page, 1);
        assert_eq!(search.tag, None);
        assert_eq!(search.api_key, "k");
        assert_eq!(search.user_agent.as_deref(), Some("curl"));
    }

    #[test]
    fn reports_every_missing_or_unparsable_field() {
        let err = ctx("/?page=abc", &[]).validate::<Search>().unwrap_err();
        assert_eq!(err.status(), 422);
        let errors = err.validation_errors().unwrap();
        assert_eq!(errors.field("q"), ["is required"]);
        assert_eq!(errors.field("page"), ["has an invalid value"]);
        assert_eq!(errors.field("api_key"), ["is required"]);
    }

    #[test]
    fn checks_rules_on_numbers_strings_and_options() {
        let err = ctx("/?q=&page=101&tag=toolong", &[("x-api-key", "k")])
            .validate::<Search>()
            .unwrap_err();
        let errors = err.validation_errors().unwrap();
        assert_eq!(errors.field("q"), ["must be at least 1 character"]);
        assert_eq!(errors.field("page"), ["must be at most 100"]);
        assert_eq!(errors.field("tag"), ["must be at most 5 characters"]);
    }
}
