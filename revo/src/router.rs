use axum::extract::Request;
use axum::routing::{self, MethodRouter};

use crate::{Context, Handler};

/// Collects routes. You get one inside [`App::with_router`](crate::App::with_router).
#[derive(Default)]
pub struct Router {
    inner: axum::Router,
}

impl Router {
    pub fn get<M>(&mut self, path: &str, handler: impl Handler<M>) -> &mut Self {
        self.route(path, routing::get(adapt(handler)))
    }

    pub fn post<M>(&mut self, path: &str, handler: impl Handler<M>) -> &mut Self {
        self.route(path, routing::post(adapt(handler)))
    }

    pub fn put<M>(&mut self, path: &str, handler: impl Handler<M>) -> &mut Self {
        self.route(path, routing::put(adapt(handler)))
    }

    pub fn patch<M>(&mut self, path: &str, handler: impl Handler<M>) -> &mut Self {
        self.route(path, routing::patch(adapt(handler)))
    }

    pub fn delete<M>(&mut self, path: &str, handler: impl Handler<M>) -> &mut Self {
        self.route(path, routing::delete(adapt(handler)))
    }

    pub(crate) fn into_inner(self) -> axum::Router {
        self.inner
    }

    fn route(&mut self, path: &str, method_router: MethodRouter) -> &mut Self {
        self.inner = std::mem::take(&mut self.inner).route(path, method_router);
        self
    }
}

/// Wraps a revo handler in an axum handler that takes the whole request.
fn adapt<M, H: Handler<M>>(
    handler: H,
) -> impl Fn(Request) -> std::pin::Pin<Box<dyn Future<Output = axum::response::Response> + Send>>
+ Clone
+ Send
+ Sync
+ 'static {
    move |request: Request| {
        let handler = handler.clone();
        Box::pin(async move { handler.call(Context::new(request)).await })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_sync_and_async_handlers() {
        let mut router = Router::default();
        router
            .get("/", |_ctx: Context| "sync")
            .post("/", |_ctx: Context| async { "async" })
            .delete("/items", |ctx: Context| ctx.uri().to_string());
    }
}
