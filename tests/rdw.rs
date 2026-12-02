//! Port of `RdwTest`.
#![cfg(test)]

pub mod common;

use std::sync::Arc;

use common::{SpyTransport, fixture_json};
use rdw_opendata::records::{
    OdometerJudgementExplanation, RegisteredVehicle, RegisteredVehicleAxle,
    RegisteredVehicleBodywork, RegisteredVehicleBodyworkSpecification, RegisteredVehicleClass,
    RegisteredVehicleFuel, RegisteredVehicleSpecialFeature, RegisteredVehicleSubcategory,
    RegisteredVehicleTrackSet,
};
use rdw_opendata::{Configuration, DatasetId, HttpResponse, Rdw, Record, SocrataClient};
use serde_json::json;

#[test]
fn exposes_dataset_registry_and_configuration() {
    let rdw = Rdw::new();

    assert_eq!(rdw.datasets().all().len(), 10);
    assert_eq!(
        rdw.configuration().base_url,
        Configuration::DEFAULT_BASE_URL
    );
}

#[test]
fn configuration_reads_through_the_injected_client() {
    let configuration = Configuration::default().with_app_token("tok-from-http");
    let rdw = Rdw::from_client(SocrataClient::new(configuration));

    assert_eq!(
        rdw.configuration().app_token.as_deref(),
        Some("tok-from-http")
    );
}

fn dataset_of<R: Record>(_: &rdw_opendata::QueryBuilder<R>) -> DatasetId {
    R::schema().dataset_id
}

#[test]
fn typed_builder_methods_bind_to_the_matching_dataset_and_record() {
    let rdw = Rdw::new();

    assert_eq!(
        dataset_of(&rdw.registered_vehicles()),
        DatasetId::RegisteredVehicles
    );
    assert_eq!(
        dataset_of(&rdw.registered_vehicle_fuels()),
        DatasetId::RegisteredVehicleFuels
    );
    assert_eq!(
        dataset_of(&rdw.registered_vehicle_axles()),
        DatasetId::RegisteredVehicleAxles
    );
    assert_eq!(
        dataset_of(&rdw.registered_vehicle_bodyworks()),
        DatasetId::RegisteredVehicleBodyworks
    );
    assert_eq!(
        dataset_of(&rdw.registered_vehicle_bodywork_specifications()),
        DatasetId::RegisteredVehicleBodyworkSpecifications
    );
    assert_eq!(
        dataset_of(&rdw.registered_vehicle_classes()),
        DatasetId::RegisteredVehicleClasses
    );
    assert_eq!(
        dataset_of(&rdw.registered_vehicle_subcategories()),
        DatasetId::RegisteredVehicleSubcategories
    );
    assert_eq!(
        dataset_of(&rdw.registered_vehicle_special_features()),
        DatasetId::RegisteredVehicleSpecialFeatures
    );
    assert_eq!(
        dataset_of(&rdw.registered_vehicle_track_sets()),
        DatasetId::RegisteredVehicleTrackSets
    );
    assert_eq!(
        dataset_of(&rdw.odometer_judgement_explanations()),
        DatasetId::OdometerJudgementExplanations
    );
}

#[test]
fn every_record_reports_the_schema_of_its_dataset() {
    assert_eq!(RegisteredVehicle::schema().record, "RegisteredVehicle");
    assert_eq!(
        RegisteredVehicleFuel::schema().record,
        "RegisteredVehicleFuel"
    );
    assert_eq!(
        RegisteredVehicleAxle::schema().record,
        "RegisteredVehicleAxle"
    );
    assert_eq!(
        RegisteredVehicleBodywork::schema().record,
        "RegisteredVehicleBodywork"
    );
    assert_eq!(
        RegisteredVehicleBodyworkSpecification::schema().record,
        "RegisteredVehicleBodyworkSpecification"
    );
    assert_eq!(
        RegisteredVehicleClass::schema().record,
        "RegisteredVehicleClass"
    );
    assert_eq!(
        RegisteredVehicleSubcategory::schema().record,
        "RegisteredVehicleSubcategory"
    );
    assert_eq!(
        RegisteredVehicleSpecialFeature::schema().record,
        "RegisteredVehicleSpecialFeature"
    );
    assert_eq!(
        RegisteredVehicleTrackSet::schema().record,
        "RegisteredVehicleTrackSet"
    );
    assert_eq!(
        OdometerJudgementExplanation::schema().record,
        "OdometerJudgementExplanation"
    );
}

#[test]
fn relations_returns_a_loader_bound_to_this_rdw_instance() {
    let rdw = Rdw::new();

    assert!(
        rdw.relations()
            .fuels_for(&RegisteredVehicle::default())
            .is_err()
    );
}

#[tokio::test]
async fn raw_rows_delegates_to_the_socrata_client() {
    let transport = SpyTransport::new(vec![common::json_response(
        &json!([{"kenteken": "AB-123-C"}]),
    )]);
    let rdw = Rdw::with_transport(
        Configuration::default(),
        Arc::<SpyTransport>::clone(&transport),
    );

    let rows = rdw
        .raw_rows(DatasetId::RegisteredVehicles, [("kenteken", "AB-123-C")])
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kenteken"], "AB-123-C");
    assert_eq!(transport.last().query_value("kenteken"), Some("AB-123-C"));
}

#[tokio::test]
async fn raw_metadata_delegates_to_the_socrata_client() {
    let transport = SpyTransport::new(vec![HttpResponse::new(
        200,
        fixture_json("metadata_stub.json").to_string(),
    )]);
    let rdw = Rdw::with_transport(
        Configuration::default(),
        Arc::<SpyTransport>::clone(&transport),
    );

    let metadata = rdw
        .raw_metadata(DatasetId::RegisteredVehicles)
        .await
        .unwrap();

    assert_eq!(metadata["id"], "m9d7-ebf2");
    assert!(
        transport
            .last()
            .url()
            .ends_with("/api/views/m9d7-ebf2.json")
    );
}
