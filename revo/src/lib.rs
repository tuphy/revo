//! Revo: a small web framework built on axum.

// Lets the derive macros refer to `::revo` from inside this crate too (e.g. in tests).
extern crate self as revo;

mod app;
mod context;
mod error;
mod handler;
mod router;
mod validation;

#[doc(hidden)]
pub mod __private;

pub use app::App;
pub use axum::response::{IntoResponse, Response};
pub use context::Context;
pub use error::{Error, Result};
pub use handler::Handler;
pub use revo_macros::{Request, Validate};
pub use router::Router;
pub use validation::{Request, Validate, ValidationErrors};
