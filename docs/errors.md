---
title: Errors
weight: 8
---

Every fallible call returns `rdw_opendata::Error`. Match on the variant for control flow:

| Variant | Raised when |
|---|---|
| `Http { status, body }` | A non-2xx response other than 429. |
| `RateLimit { retry_after, body }` | HTTP 429. `retry_after` is parsed from the `Retry-After` header, as seconds or an HTTP date. |
| `Transport(message)` | No response at all: DNS, TLS, timeout. `status()` reports `0`. |
| `InvalidResponse(message)` | Malformed JSON, or a scalar, an object where a list was expected, and so on. |
| `DatasetIdNotFound(id)` / `DatasetNameNotFound(name)` | Looking up an unknown dataset. |
| `InvalidQuery(message)` | An argument the query builder cannot encode. See [the query builder](query-builder.md). |
| `InvalidSchema(message)` | A dataset schema or vocabulary is inconsistent. |
| `MissingRelationKey(property)` | A [relation](relations.md) join key is missing on the source record. |

Helpers: `status()`, `retry_after()`, `is_rate_limit()` and `response_body()`.

```rust,no_run
use rdw_opendata::{Error, Rdw};

# #[tokio::main(flavor = "current_thread")]
# async fn main() {
let rdw = Rdw::new();
match rdw.registered_vehicles().get().await {
    Ok(vehicles) => println!("{} vehicles", vehicles.len()),
    Err(error) if error.is_rate_limit() => {
        if let Some(delay) = error.retry_after() {
            tokio::time::sleep(delay).await;
        }
    }
    Err(Error::Http { status, .. }) => eprintln!("RDW answered {status}"),
    Err(error) => eprintln!("{error}"),
}
# }
```
