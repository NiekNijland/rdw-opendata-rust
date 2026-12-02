//! Port of `FakeRdwTest`.
#![cfg(test)]
#![cfg(feature = "testing")]

use rdw_opendata::fields::RegisteredVehicleField;
use rdw_opendata::testing::FakeRdw;
use rdw_opendata::{DatasetId, Error};
use serde_json::json;

#[tokio::test]
async fn hydrates_seeded_rows_through_the_real_query_builder() {
    let rdw = FakeRdw::new().with_registered_vehicles([json!({
        "kenteken": "AB123C",
        "merk": "HONDA",
        "handelsbenaming": "CBR600RR",
        "cilinderinhoud": "599",
    })]);

    let record = rdw
        .registered_vehicles()
        .where_eq(RegisteredVehicleField::Brand, "HONDA")
        .first()
        .await
        .unwrap()
        .expect("seeded row");

    assert_eq!(record.license_plate.as_deref(), Some("AB123C"));
    assert_eq!(record.commercial_name.as_deref(), Some("CBR600RR"));
    assert_eq!(record.engine_displacement, Some(599));
}

#[tokio::test]
async fn serves_each_dataset_independently() {
    let rdw = FakeRdw::new()
        .with_registered_vehicles([json!({"kenteken": "AB123C"})])
        .with_registered_vehicle_fuels([
            json!({"kenteken": "AB123C", "nettomaximumvermogen": "88"}),
        ]);

    let fuel = rdw
        .registered_vehicle_fuels()
        .first()
        .await
        .unwrap()
        .unwrap();
    let vehicle = rdw.registered_vehicles().first().await.unwrap().unwrap();

    assert_eq!(fuel.net_maximum_power.as_deref(), Some("88"));
    assert_eq!(vehicle.license_plate.as_deref(), Some("AB123C"));
}

#[tokio::test]
async fn returns_empty_when_a_dataset_has_no_seeded_rows() {
    let rdw = FakeRdw::new();

    assert!(rdw.registered_vehicles().first().await.unwrap().is_none());
    assert_eq!(rdw.registered_vehicles().get().await.unwrap(), Vec::new());
}

#[tokio::test]
async fn records_requests_for_assertions() {
    let rdw = FakeRdw::new().with_registered_vehicles([]);

    rdw.registered_vehicles()
        .where_eq(RegisteredVehicleField::Brand, "HONDA")
        .get()
        .await
        .unwrap();

    let requests = rdw.recorded_requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].dataset, DatasetId::RegisteredVehicles.as_str());
    assert_eq!(requests[0].query.get("$where"), Some("merk = 'HONDA'"));
}

#[tokio::test]
async fn simulates_a_dataset_failure_until_cleared() {
    let rdw = FakeRdw::new().with_registered_vehicles([json!({"kenteken": "AB123C"})]);
    rdw.fail_with(DatasetId::RegisteredVehicles);

    let error = rdw.registered_vehicles().get().await.unwrap_err();
    assert!(matches!(error, Error::Http { status: 500, .. }));

    rdw.clear_failure(DatasetId::RegisteredVehicles);
    let record = rdw.registered_vehicles().first().await.unwrap().unwrap();
    assert_eq!(record.license_plate.as_deref(), Some("AB123C"));
}

#[tokio::test]
async fn simulates_a_rate_limit() {
    let rdw = FakeRdw::new();
    rdw.fail_with_error(
        DatasetId::RegisteredVehicles,
        Error::RateLimit {
            retry_after: Some(std::time::Duration::from_secs(5)),
            body: None,
        },
    );

    let error = rdw.registered_vehicles().get().await.unwrap_err();

    assert_eq!(error.retry_after(), Some(std::time::Duration::from_secs(5)));
}

#[tokio::test]
async fn does_not_support_metadata_fetches() {
    let rdw = FakeRdw::new();

    let error = rdw
        .raw_metadata(DatasetId::RegisteredVehicles)
        .await
        .unwrap_err();

    assert!(error.to_string().contains("metadata"));
}
