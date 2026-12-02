---
title: Installation
weight: 3
---

Requires Rust 1.89 or newer. Install Rust using [rustup](https://rustup.rs/).

Add the crate to your `Cargo.toml`. The client is async and uses `reqwest` with rustls, so you need an async runtime such as `tokio`:

```toml
[dependencies]
rdw-opendata = { git = "https://github.com/NiekNijland/rdw-opendata-rust" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The crate is not published to crates.io yet.

## Features

| Feature | Default | Enables |
|---|---|---|
| `testing` | no | The `rdw_opendata::testing` module with `FakeRdw` and `FakeTransport`. See [testing](testing.md). |

## Configuration

```rust
use std::time::Duration;
use rdw_opendata::{Configuration, Rdw};

let rdw = Rdw::with_configuration(
    Configuration::default()
        .with_app_token("YOUR_SOCRATA_APP_TOKEN")
        .with_user_agent("your-app/1.0")
        .with_timeout(Duration::from_secs(10)),
);
# let _ = rdw;
```

The app token is optional and raises your Socrata rate limit.

## Custom HTTP

All HTTP goes through the small [`HttpTransport`](https://docs.rs/rdw-opendata) trait. The default implementation uses `reqwest`. To plug in your own stack, or a fake, implement the trait and pass it to `Rdw::with_transport`.
