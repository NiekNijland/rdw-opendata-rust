---
title: Usage
weight: 4
---

Create an `Rdw` and call one method per dataset. Each returns a typed [`QueryBuilder`](query-builder.md).

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField;
use rdw_opendata::Rdw;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rdw = Rdw::new();

let vehicle = rdw
    .registered_vehicles()
    .where_eq(RegisteredVehicleField::LicensePlate, "6ZNS30")
    .first()
    .await?;

if let Some(vehicle) = vehicle {
    println!("registered: {:?}", vehicle.registration_date);
    println!("apk: {:?}", vehicle.apk_expiry_date);
}
# Ok(())
# }
```

## Supported datasets

| Method on `Rdw` | RDW dataset id | Record |
|---|---|---|
| `registered_vehicles()` | `m9d7-ebf2` | `records::RegisteredVehicle` |
| `registered_vehicle_fuels()` | `8ys7-d773` | `records::RegisteredVehicleFuel` |
| `registered_vehicle_axles()` | `3huj-srit` | `records::RegisteredVehicleAxle` |
| `registered_vehicle_bodyworks()` | `vezc-m2t6` | `records::RegisteredVehicleBodywork` |
| `registered_vehicle_bodywork_specifications()` | `jhie-znh9` | `records::RegisteredVehicleBodyworkSpecification` |
| `registered_vehicle_classes()` | `kmfi-hrps` | `records::RegisteredVehicleClass` |
| `registered_vehicle_subcategories()` | `2ba7-embk` | `records::RegisteredVehicleSubcategory` |
| `registered_vehicle_special_features()` | `7ug8-2dtt` | `records::RegisteredVehicleSpecialFeature` |
| `registered_vehicle_track_sets()` | `3xwf-ince` | `records::RegisteredVehicleTrackSet` |
| `odometer_judgement_explanations()` | `jqs4-4kvw` | `records::OdometerJudgementExplanation` |

## Records

Every record field is an `Option`. Missing, empty or uncastable values are `None`, so an unexpected value never crashes hydration.

| RDW type | Rust type |
|---|---|
| text | `Option<String>` |
| integer | `Option<i64>` |
| decimal | `Option<String>` (kept as text, no precision loss) |
| `Ja` / `Nee` | `Option<bool>` |
| calendar date | `Option<chrono::DateTime<Utc>>` at midnight UTC |

Records implement `Default`, so tests can build them with `..Default::default()`.

## Raw access

To bypass the typed builder, for ad-hoc queries or the metadata document RDW publishes:

```rust,no_run
use rdw_opendata::{DatasetId, Rdw};

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rdw = Rdw::new();

let rows = rdw
    .raw_rows(
        DatasetId::RegisteredVehicles,
        [
            ("$where", "kenteken = 'AB12CD'"),
            ("$select", "kenteken, merk, handelsbenaming"),
        ],
    )
    .await?;

let metadata = rdw.raw_metadata(DatasetId::RegisteredVehicles).await?;
# let _ = (rows, metadata);
# Ok(())
# }
```

## Resilience

Retries, backoff, request delays, a request window, a proxy and request statistics are configured on `Configuration`. See [resilience](resilience.md).
