---
title: Relations
weight: 6
---

A registered vehicle is the entry point for every other dataset. Relations return pre-filtered query builders, so you can chain more filters before hitting the API:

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
    .await?
    .expect("vehicle exists");

let relations = rdw.relations();
let fuels = relations.fuels_for(&vehicle)?.get().await?;
let axles = relations.axles_for(&vehicle)?.get().await?;
let bodyworks = relations.bodyworks_for(&vehicle)?.get().await?;
let subcategories = relations.subcategories_for(&vehicle)?.get().await?;
let specials = relations.special_features_for(&vehicle)?.get().await?;
let track_sets = relations.track_sets_for(&vehicle)?.get().await?;
let judgement = relations.odometer_judgement_for(&vehicle)?.first().await?;

// Composite key: bodywork to bodywork specifications and vehicle classes.
if let Some(bodywork) = bodyworks.first() {
    let specifications = relations.specifications_for(bodywork)?.get().await?;
    let vehicle_classes = relations.vehicle_classes_for(bodywork)?.get().await?;
    # let _ = (specifications, vehicle_classes);
}
# let _ = (fuels, axles, subcategories, specials, track_sets, judgement);
# Ok(())
# }
```

Relations fail with `Error::MissingRelationKey` when a required join key is missing, `None` or blank on the source record. That prevents accidentally querying "everything where kenteken is null".

```rust
use rdw_opendata::records::RegisteredVehicle;
use rdw_opendata::{Error, Rdw};

let rdw = Rdw::new();
let error = rdw.relations().fuels_for(&RegisteredVehicle::default()).unwrap_err();

assert_eq!(error, Error::MissingRelationKey("license_plate"));
```
