//! Port of `RelationsTest`.

mod common;

use common::{SpyTransport, rdw};
use rdw_opendata::records::{RegisteredVehicle, RegisteredVehicleBodywork};
use rdw_opendata::{Error, HttpResponse};

fn empty_response() -> Vec<HttpResponse> {
    vec![HttpResponse::new(200, "[]")]
}

fn vehicle(plate: &str) -> RegisteredVehicle {
    RegisteredVehicle {
        license_plate: Some(plate.to_owned()),
        ..Default::default()
    }
}

async fn assert_plate_filter(transport: &SpyTransport, dataset: &str) {
    let request = transport.last();
    assert_eq!(request.query_value("$where"), Some("kenteken = '6ZNS30'"));
    assert!(request.url().contains(&format!("/resource/{dataset}.json")));
}

#[tokio::test]
async fn fuels_relation_filters_by_license_plate() {
    let (rdw, transport) = rdw(empty_response());

    rdw.relations()
        .fuels_for(&vehicle("6ZNS30"))
        .unwrap()
        .get()
        .await
        .unwrap();

    assert_plate_filter(&transport, "8ys7-d773").await;
}

#[tokio::test]
async fn axles_relation_filters_by_license_plate() {
    let (rdw, transport) = rdw(empty_response());

    rdw.relations()
        .axles_for(&vehicle("6ZNS30"))
        .unwrap()
        .get()
        .await
        .unwrap();

    assert_plate_filter(&transport, "3huj-srit").await;
}

#[tokio::test]
async fn bodyworks_relation_filters_by_license_plate() {
    let (rdw, transport) = rdw(empty_response());

    rdw.relations()
        .bodyworks_for(&vehicle("6ZNS30"))
        .unwrap()
        .get()
        .await
        .unwrap();

    assert_plate_filter(&transport, "vezc-m2t6").await;
}

#[tokio::test]
async fn subcategories_relation_filters_by_license_plate() {
    let (rdw, transport) = rdw(empty_response());

    rdw.relations()
        .subcategories_for(&vehicle("6ZNS30"))
        .unwrap()
        .get()
        .await
        .unwrap();

    assert_plate_filter(&transport, "2ba7-embk").await;
}

#[tokio::test]
async fn special_features_relation_filters_by_license_plate() {
    let (rdw, transport) = rdw(empty_response());

    rdw.relations()
        .special_features_for(&vehicle("6ZNS30"))
        .unwrap()
        .get()
        .await
        .unwrap();

    assert_plate_filter(&transport, "7ug8-2dtt").await;
}

#[tokio::test]
async fn track_sets_relation_filters_by_license_plate() {
    let (rdw, transport) = rdw(empty_response());

    rdw.relations()
        .track_sets_for(&vehicle("6ZNS30"))
        .unwrap()
        .get()
        .await
        .unwrap();

    assert_plate_filter(&transport, "3xwf-ince").await;
}

#[tokio::test]
async fn odometer_judgement_relation_filters_by_code() {
    let (rdw, transport) = rdw(empty_response());
    let source = RegisteredVehicle {
        odometer_judgement_code: Some("01".to_owned()),
        ..Default::default()
    };

    rdw.relations()
        .odometer_judgement_for(&source)
        .unwrap()
        .first()
        .await
        .unwrap();

    let request = transport.last();
    assert_eq!(
        request.query_value("$where"),
        Some("code_toelichting_tellerstandoordeel = '01'")
    );
    assert!(request.url().contains("/resource/jqs4-4kvw.json"));
}

#[tokio::test]
async fn bodywork_specifications_relation_uses_composite_key() {
    let (rdw, transport) = rdw(empty_response());
    let bodywork = RegisteredVehicleBodywork {
        license_plate: Some("6ZNS30".to_owned()),
        sequence_number: Some("1".to_owned()),
        ..Default::default()
    };

    rdw.relations()
        .specifications_for(&bodywork)
        .unwrap()
        .get()
        .await
        .unwrap();

    assert_eq!(
        transport.last().query_value("$where"),
        Some("(kenteken = '6ZNS30') AND (carrosserie_volgnummer = '1')")
    );
}

#[tokio::test]
async fn vehicle_classes_relation_uses_composite_key() {
    let (rdw, transport) = rdw(empty_response());
    let bodywork = RegisteredVehicleBodywork {
        license_plate: Some("6ZNS30".to_owned()),
        sequence_number: Some("2".to_owned()),
        ..Default::default()
    };

    rdw.relations()
        .vehicle_classes_for(&bodywork)
        .unwrap()
        .get()
        .await
        .unwrap();

    let request = transport.last();
    assert!(request.url().contains("/resource/kmfi-hrps.json"));
    assert_eq!(
        request.query_value("$where"),
        Some("(kenteken = '6ZNS30') AND (carrosserie_volgnummer = '2')")
    );
}

#[test]
fn relation_fails_when_join_key_is_missing() {
    let (rdw, _) = rdw(vec![]);

    let error = rdw
        .relations()
        .fuels_for(&RegisteredVehicle::default())
        .unwrap_err();

    assert_eq!(error, Error::MissingRelationKey("license_plate"));
}

#[test]
fn relation_fails_when_composite_join_partially_missing() {
    let (rdw, _) = rdw(vec![]);
    let bodywork = RegisteredVehicleBodywork {
        license_plate: Some("6ZNS30".to_owned()),
        ..Default::default()
    };

    let error = rdw.relations().specifications_for(&bodywork).unwrap_err();

    assert_eq!(error, Error::MissingRelationKey("sequence_number"));
}

#[test]
fn relation_fails_when_join_key_is_whitespace_only() {
    let (rdw, _) = rdw(vec![]);

    let error = rdw.relations().fuels_for(&vehicle("   ")).unwrap_err();

    assert!(matches!(error, Error::MissingRelationKey(_)));
    assert!(error.to_string().contains("Cannot resolve relation"));
}
