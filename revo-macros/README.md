# revo-macros

Macros for [Revo](https://github.com/tuphy/revo), a small, friendly web
framework for Rust.

**Don't depend on this crate directly.** The macros are re-exported by `revo`,
and the code they generate needs it:

```rust,ignore
use revo::{Request, Validate};

#[derive(Request, Validate)]
struct GreetingRequest {
    #[request(from = Query, default = "World")]
    #[validate(min = 3, max = 50)]
    name: String,
}
```

| Macro      | Description                                                 |
| ---------- | ----------------------------------------------------------- |
| `Request`  | Reads a struct's fields from the query, headers or body.    |
| `Validate` | Checks a struct's fields against `min` and `max` rules.     |
| `RequestSchema` | Describes a request struct in the API docs.            |
| `#[openapi]` | Adds a handler to the API docs.                           |

The derives work on structs with named fields. See the
[Revo README](https://github.com/tuphy/revo#validation) for all options.
`RequestSchema` and `#[openapi]` need the `openapi` feature of `revo`. See the
[revo-openapi README](https://github.com/tuphy/revo/tree/main/revo-openapi).

## License

MIT
