# Revo

A small, friendly web framework for Rust, built on [axum](https://github.com/tokio-rs/axum).

```rust
use revo::{App, Context};

#[tokio::main]
async fn main() {
    let app = App::new()
        // Load .env file with default values as fallback
        .configure()
        .with_router(|router| {
            router.get("/", |_ctx: Context| "Hello, World!");
        });

    // Running on http://0.0.0.0:3000 by default
    app.run().await.unwrap();
}
```

## Installation

Revo is not on crates.io yet. Add it from Git, together with Tokio:

```toml
[dependencies]
revo = { git = "https://github.com/tuphy/revo" }
tokio = { version = "1", features = ["full"] }
```

## Routing

`with_router` gives you a router to add routes to. Routes can be chained, and
`with_router` can be called more than once.

```rust
App::new().with_router(|router| {
    router
        .get("/", |_ctx: Context| "home")
        .post("/items", |_ctx: Context| "created")
        .delete("/items", |_ctx: Context| "deleted");
});
```

Available methods: `get`, `post`, `put`, `patch`, `delete`.

## Handlers

A handler takes a `Context` and returns anything that implements
`IntoResponse`, such as a string or a status code. It can be a plain closure or
an async one:

```rust
router.get("/sync", |_ctx: Context| "plain");
router.get("/async", |_ctx: Context| async { "async" });
```

`Context` gives access to the request:

| Method           | Returns                               |
| ---------------- | ------------------------------------- |
| `method()`       | the HTTP method                       |
| `uri()`          | the request URI                       |
| `headers()`      | the request headers                   |
| `into_request()` | the whole request, including its body |

## Validation

Derive `Request` to read a struct from the request, and `Validate` to check it.
`ctx.validate()` does both:

```rust
use revo::{App, Context, Request, Validate};

#[derive(Request, Validate)]
struct GreetingRequest {
    #[request(from = Query, default = "World")]
    #[validate(min = 3, max = 50)]
    name: String,
}

router.get("/", |ctx: Context| -> revo::Result<String> {
    let data: GreetingRequest = ctx.validate()?;
    Ok(format!("Hello, {}!", data.name))
});
```

A handler that uses `?` must say it returns `revo::Result<...>` and wrap its
value in `Ok(...)`. On failure, `?` returns a `422` response listing every
problem at once:

```json
{
  "message": "The request is invalid.",
  "errors": { "name": ["must be at least 3 characters"] }
}
```

`#[request(...)]` options:

| Option    | Description                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------- |
| `from`    | Where the value comes from: `Query` or `Header`. Required.                                        |
| `name`    | The query parameter or header name. Defaults to the field name (headers: `api_key` → `api-key`). |
| `default` | Used when the value is missing, e.g. `default = "World"` or `default = 1`.                        |

A field is required unless it is an `Option` or has a `default`. Its type can
be anything that implements `FromStr`, such as `String`, `u32` or `bool`.

`#[validate(...)]` rules:

| Rule  | Strings              | `Vec`s          | Numbers       |
| ----- | -------------------- | --------------- | ------------- |
| `min` | at least n characters | at least n items | at least n    |
| `max` | at most n characters  | at most n items  | at most n     |

Bounds are inclusive, and an `Option` that is `None` passes.

## Configuration

`configure()` loads a `.env` file from the working directory, if there is one,
then reads these environment variables. Anything not set keeps its default.

| Variable       | Default        | Description                                   |
| -------------- | -------------- | --------------------------------------------- |
| `HTTP_ADDRESS` | `0.0.0.0:3000` | Address the server listens on                 |
| `RUST_LOG`     | `info`         | Log level, e.g. `debug`, `warn`, `revo=debug` |

A missing `.env` file is fine. A `.env` file that cannot be parsed makes `run()`
return an error.

## Logging

`run()` logs to the terminal at level `info`, starting with the address it is
listening on:

```
INFO revo::app: Running HTTP server on http://0.0.0.0:3000
```

Change the level with `RUST_LOG`. If your application sets up its own
[`tracing`](https://github.com/tokio-rs/tracing) subscriber first, Revo uses
yours instead.

## Examples

Run the examples from the repository root:

```sh
cargo run -p hello-world
cargo run -p validation   # then try http://localhost:3000/?name=Al
```

## License

[MIT](LICENSE)
