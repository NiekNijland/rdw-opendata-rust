# rdw-opendata

[![CI](https://github.com/NiekNijland/rdw-opendata-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/NiekNijland/rdw-opendata-rust/actions/workflows/ci.yml)

A typed Rust client for the [RDW Open Data](https://opendata.rdw.nl) `Voertuigen` datasets. It avoids magic Dutch field strings: every dataset has a generated field enum with English variant names, every row hydrates into a typed record, and dates are `chrono::DateTime<Utc>`.

This is the Rust port of [nieknijland/rdw-opendata-php](https://github.com/NiekNijland/rdw-opendata-php).

## Installation

Requires Rust 1.89 or newer. The crate is not published to crates.io yet:

```toml
[dependencies]
rdw-opendata = { git = "https://github.com/NiekNijland/rdw-opendata-rust" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Quick start

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField;
use rdw_opendata::{Rdw, SortDirection};

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rdw = Rdw::new();

let vehicles = rdw
    .registered_vehicles()
    .where_eq(RegisteredVehicleField::CommercialName, "POLO")
    .where_eq(RegisteredVehicleField::CanBeTransferred, true)
    .order_by(RegisteredVehicleField::RegistrationDate, SortDirection::Desc)
    .limit(10)
    .get()
    .await?;

for vehicle in vehicles {
    println!(
        "{} {} {}",
        vehicle.license_plate.unwrap_or_default(),
        vehicle.brand.unwrap_or_default(),
        vehicle.commercial_name.unwrap_or_default(),
    );
    println!("  registered: {:?}", vehicle.registration_date);
    println!("  apk: {:?}", vehicle.apk_expiry_date);
}
# Ok(())
# }
```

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

Retries, backoff, request delays, a request window, a proxy and `Rdw::stats()` are configured the same way; see `docs/resilience.md`. HTTP 429 is retried first and becomes `Error::RateLimit` (with `retry_after` extracted from the `Retry-After` header) only when the retries are exhausted. 404 and 410 become `Error::NotFound` and `Error::Gone`, any other non-2xx response becomes `Error::Http`. The defaults make a single attempt, as before.

## Highlights

- **Immutable, fluent query builder** generic over the record type: `where_eq`, `where_in`, `where_between`, `where_any`, `where_not`, `search`, `select`, `group_by`, aggregates, `having_raw`, `order_by`, `limit`, `offset`, plus raw SoQL escape hatches.
- **Typed records and fields** for all ten `Voertuigen` datasets, generated from curated overrides and validated against RDW's metadata snapshots.
- **Execution**: `get`, `first`, `exists`, `pluck`, lazy `iterate` and raw `get_projection`.
- **Relations** between datasets such as `fuels_for(&vehicle)`, with composite keys.
- **Typed errors** and an `HttpTransport` trait so tests inject fakes.
- **`FakeRdw`** behind the `testing` feature.
- **Schema introspection** with value vocabularies, for dynamic consumers.

## Documentation

Full documentation lives in [docs/](docs/introduction.md):

- [Introduction](docs/introduction.md)
- [Installation and setup](docs/installation-and-setup.md)
- [Usage and supported datasets](docs/usage.md)
- [Query builder](docs/query-builder.md)
- [Relations](docs/relations.md)
- [Cookbook](docs/cookbook.md)
- [Errors](docs/errors.md)
- [Schema introspection](docs/schema-introspection.md)
- [Schema regeneration](docs/schema-regeneration.md)
- [Testing](docs/testing.md)

## Testing

```sh
cargo test --all-features
cargo xtask generate --check
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for what has changed recently.

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
