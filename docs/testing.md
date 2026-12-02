---
title: Testing
weight: 11
---

## Faking RDW in your own tests

Enable the `testing` feature in your dev-dependencies:

```toml
[dev-dependencies]
rdw-opendata = { git = "https://github.com/NiekNijland/rdw-opendata-rust", features = ["testing"] }
serde_json = "1"
```

`FakeRdw` is a drop-in `Rdw`: it dereferences to `Rdw`, and runs the real query builder and hydrator against seeded rows, so no HTTP is made. Seed raw Socrata rows (RDW field keys) per dataset. Query parameters are recorded for assertions but do not filter the returned rows, so seed exactly what the call should see.

```rust
use rdw_opendata::fields::RegisteredVehicleField;
use rdw_opendata::testing::FakeRdw;
use rdw_opendata::DatasetId;
use serde_json::json;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rdw = FakeRdw::new()
    .with_registered_vehicles([json!({
        "kenteken": "AB123C",
        "merk": "HONDA",
        "handelsbenaming": "CBR600RR",
        "cilinderinhoud": "599",
    })])
    .with_registered_vehicle_fuels([json!({"kenteken": "AB123C", "nettomaximumvermogen": "88"})]);

let record = rdw
    .registered_vehicles()
    .where_eq(RegisteredVehicleField::Brand, "HONDA")
    .first()
    .await?
    .expect("seeded row");
assert_eq!(record.license_plate.as_deref(), Some("AB123C"));
assert_eq!(record.engine_displacement, Some(599));

// Simulate a transient failure, then recover.
rdw.fail_with(DatasetId::RegisteredVehicles);
assert!(rdw.registered_vehicles().get().await.is_err());
rdw.clear_failure(DatasetId::RegisteredVehicles);

// Assert on what was requested.
let requests = rdw.recorded_requests();
assert_eq!(requests[0].dataset, "m9d7-ebf2");
# Ok(())
# }
```

`fail_with_error` simulates a specific error, for example `Error::RateLimit`. For a custom HTTP stack, `FakeTransport` is the underlying `HttpTransport`.

## Testing this crate

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo xtask generate --check
```

README.md and all Markdown pages in docs/ participate in rustdoc tests, so run the doc tests with `--all-features`: the testing guide uses the `testing` feature. Network examples use `no_run`: they compile without contacting RDW.

The default suite is fully offline. It ports the PHP package's PHPUnit suite, driving the client with an injected `HttpTransport` fake. Tests that talk to the live API are marked `#[ignore]`:

```sh
cargo test --all-features -- --ignored
```

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.89.0 --profile minimal
cargo +1.89.0 test --locked --all-targets --all-features
```
