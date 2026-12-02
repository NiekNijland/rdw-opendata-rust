---
title: Cookbook
weight: 7
---

Worked examples against the live RDW API. The numbers come from a run on `2026-05-16` of the PHP package and are only here to show the result shape.

## Count: how many white VW Ups are insured?

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rows = Rdw::new()
    .registered_vehicles()
    .where_eq(F::Brand, "VOLKSWAGEN")
    .where_eq(F::CommercialName, "UP")
    .where_eq(F::PrimaryColor, "WIT")
    .where_eq(F::IsWamInsured, true)
    .count(None, "count")
    .get_projection()
    .await?;
// rows[0]["count"] == "21084"
# let _ = rows;
# Ok(())
# }
```

## Fuzzy model search with an OR group

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rows = Rdw::new()
    .registered_vehicles()
    .where_eq(F::Brand, "VOLKSWAGEN")
    .where_any(|q| {
        q.where_starts_with(F::CommercialName, "GTI")
            .where_contains(F::CommercialName, "R32")
    })
    .where_eq(F::IsWamInsured, true)
    .count(None, "count")
    .get_projection()
    .await?;
# let _ = rows;
# Ok(())
# }
```

`where_contains` is case-insensitive (Socrata `contains()`), `where_starts_with` is case-sensitive (Socrata `starts_with()`). Use `where_like` with `%` wildcards for SQL style patterns.

## Date range: VWs first admitted in 2020 to 2024

```rust,no_run
use chrono::{TimeZone, Utc};
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rows = Rdw::new()
    .registered_vehicles()
    .where_eq(F::Brand, "VOLKSWAGEN")
    .where_between(
        F::FirstAdmissionDate,
        Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap(),
        Utc.with_ymd_and_hms(2024, 12, 31, 0, 0, 0).unwrap(),
    )
    .count(None, "count")
    .get_projection()
    .await?;
// rows[0]["count"] == "348046"
# let _ = rows;
# Ok(())
# }
```

## Pluck: every license plate of a model variant

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::{Rdw, SortDirection};

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let plates = Rdw::new()
    .registered_vehicles()
    .where_eq(F::Brand, "VOLKSWAGEN")
    .where_eq(F::CommercialName, "UP")
    .where_eq(F::PrimaryColor, "WIT")
    .order_by(F::LicensePlate, SortDirection::Asc)
    .limit(5)
    .pluck(F::LicensePlate)
    .await?;
// ["00TKZ5", "00TKZ6", "00TPB4", "00TPL4", "00TTL4"]
# let _ = plates;
# Ok(())
# }
```

`pluck` of a date field returns `FieldValue::Date`. The cast goes through the same rules the typed records use.

## Existence probe without hydration

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let found = Rdw::new()
    .registered_vehicles()
    .where_eq(F::LicensePlate, "ZZ-ZZ-ZZ")
    .exists()
    .await?;
assert!(!found);
# Ok(())
# }
```

## Full-text search across all string columns

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let hit = Rdw::new()
    .registered_vehicles()
    .search("polo gti")
    .where_eq(F::Brand, "VOLKSWAGEN")
    .select([F::LicensePlate, F::CommercialName])
    .first()
    .await?;
# let _ = hit;
# Ok(())
# }
```

`$q` is tokenized on whitespace and rows must contain every token. It is slow on big datasets without an app token, so narrow it with a `where` first.

## Debugging: inspect the SoQL the builder will emit

```rust
use chrono::{TimeZone, Utc};
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

let params = Rdw::new()
    .registered_vehicles()
    .where_eq(F::Brand, "VOLKSWAGEN")
    .where_between(
        F::FirstAdmissionDate,
        Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap(),
        Utc.with_ymd_and_hms(2024, 12, 31, 0, 0, 0).unwrap(),
    )
    .to_soql_params()
    .unwrap();

assert_eq!(
    params.get("$where"),
    Some(
        "(merk = 'VOLKSWAGEN') AND (datum_eerste_toelating_dt BETWEEN \
         '2020-01-01T00:00:00.000' AND '2024-12-31T00:00:00.000')"
    )
);
```

`to_soql_params` returns the exact `$select`/`$where`/`$order`/... that will be sent to Socrata, without performing the request.
