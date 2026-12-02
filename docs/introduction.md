---
title: Introduction
weight: 1
---

A typed Rust client for the [RDW Open Data](https://opendata.rdw.nl) `Voertuigen` (vehicles) datasets, served by Socrata.

- Never type a Dutch field string: every dataset has a generated field enum with English variant names.
- Every row hydrates into a typed record. Dates are `chrono::DateTime<Utc>` at midnight UTC and `Ja`/`Nee` indicators are `bool`.
- An immutable, fluent SoQL query builder that is generic over the record type.
- Typed errors, including rate limiting with the `Retry-After` delay.
- Typed relations between datasets, and fakes for your own tests behind the `testing` feature.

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
}
# Ok(())
# }
```

This is the Rust port of [nieknijland/rdw-opendata-php](https://github.com/NiekNijland/rdw-opendata-php).

Continue with [installation](installation-and-setup.md) and [usage](usage.md).
