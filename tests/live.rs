//! Live tests against opendata.rdw.nl. Run with `cargo test -- --ignored`.
#![cfg(test)]

use rdw_opendata::Rdw;
use rdw_opendata::fields::RegisteredVehicleField;

#[tokio::test]
#[ignore = "talks to the live RDW API"]
async fn fetches_a_registered_vehicle_by_license_plate() {
    let rdw = Rdw::new();

    let vehicle = rdw
        .registered_vehicles()
        .where_eq(RegisteredVehicleField::LicensePlate, "6ZNS30")
        .first()
        .await
        .unwrap();

    assert!(vehicle.is_some());
}

#[tokio::test]
#[ignore = "talks to the live RDW API"]
async fn counts_registered_vehicles_with_an_aggregate_projection() {
    let rdw = Rdw::new();

    let rows = rdw
        .registered_vehicles()
        .where_eq(RegisteredVehicleField::Brand, "VOLKSWAGEN")
        .count(None, "n")
        .get_projection()
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    assert!(rows[0].contains_key("n"));
}

#[tokio::test]
#[ignore = "talks to the live RDW API"]
async fn fetches_dataset_metadata() {
    let rdw = Rdw::new();

    let metadata = rdw
        .raw_metadata(rdw_opendata::DatasetId::RegisteredVehicles)
        .await
        .unwrap();

    assert_eq!(metadata["id"], "m9d7-ebf2");
}
