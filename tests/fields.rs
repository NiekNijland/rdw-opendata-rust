//! Consistency between the generated field enums and the generated schemas.
#![cfg(test)]

use rdw_opendata::fields::{
    OdometerJudgementExplanationField, RegisteredVehicleAxleField, RegisteredVehicleBodyworkField,
    RegisteredVehicleBodyworkSpecificationField, RegisteredVehicleClassField,
    RegisteredVehicleFuelField, RegisteredVehicleSpecialFeatureField,
    RegisteredVehicleSubcategoryField, RegisteredVehicleTrackSetField,
};
use rdw_opendata::records::{
    OdometerJudgementExplanation, RegisteredVehicle, RegisteredVehicleAxle,
    RegisteredVehicleBodywork, RegisteredVehicleBodyworkSpecification, RegisteredVehicleClass,
    RegisteredVehicleFuel, RegisteredVehicleSpecialFeature, RegisteredVehicleSubcategory,
    RegisteredVehicleTrackSet,
};
use rdw_opendata::schema::CastType;
use rdw_opendata::{Field, Record};

fn assert_fields_match_schema<R: Record>(fields: &[R::Field]) {
    let schema = R::schema();
    assert_eq!(
        fields.len(),
        schema.exposed_fields().count(),
        "{} exposes every schema field",
        schema.record
    );
    for field in fields {
        let descriptor = schema
            .find_by_variant(field.name())
            .unwrap_or_else(|| panic!("{} has no descriptor for {field:?}", schema.record));
        assert_eq!(field.rdw_key(), descriptor.rdw_key, "key of {field:?}");
        assert_eq!(field.cast_type(), descriptor.cast, "cast of {field:?}");
        assert!(descriptor.is_exposed(), "{field:?} is exposed");
    }
}

#[test]
fn registered_vehicle_fields_match_their_schema() {
    assert_fields_match_schema::<RegisteredVehicle>(
        rdw_opendata::fields::RegisteredVehicleField::ALL,
    );
}

#[test]
fn registered_vehicle_fuel_fields_match_their_schema() {
    assert_fields_match_schema::<RegisteredVehicleFuel>(RegisteredVehicleFuelField::ALL);
}

#[test]
fn registered_vehicle_axle_fields_match_their_schema() {
    assert_fields_match_schema::<RegisteredVehicleAxle>(RegisteredVehicleAxleField::ALL);
}

#[test]
fn registered_vehicle_bodywork_fields_match_their_schema() {
    assert_fields_match_schema::<RegisteredVehicleBodywork>(RegisteredVehicleBodyworkField::ALL);
}

#[test]
fn registered_vehicle_bodywork_specification_fields_match_their_schema() {
    assert_fields_match_schema::<RegisteredVehicleBodyworkSpecification>(
        RegisteredVehicleBodyworkSpecificationField::ALL,
    );
}

#[test]
fn registered_vehicle_class_fields_match_their_schema() {
    assert_fields_match_schema::<RegisteredVehicleClass>(RegisteredVehicleClassField::ALL);
}

#[test]
fn registered_vehicle_subcategory_fields_match_their_schema() {
    assert_fields_match_schema::<RegisteredVehicleSubcategory>(
        RegisteredVehicleSubcategoryField::ALL,
    );
}

#[test]
fn registered_vehicle_special_feature_fields_match_their_schema() {
    assert_fields_match_schema::<RegisteredVehicleSpecialFeature>(
        RegisteredVehicleSpecialFeatureField::ALL,
    );
}

#[test]
fn registered_vehicle_track_set_fields_match_their_schema() {
    assert_fields_match_schema::<RegisteredVehicleTrackSet>(RegisteredVehicleTrackSetField::ALL);
}

#[test]
fn odometer_judgement_explanation_fields_match_their_schema() {
    assert_fields_match_schema::<OdometerJudgementExplanation>(
        OdometerJudgementExplanationField::ALL,
    );
}

#[test]
fn cast_types_use_the_override_file_spelling() {
    let names: Vec<&str> = CastType::ALL.into_iter().map(CastType::as_str).collect();

    assert_eq!(
        names,
        [
            "string",
            "integer",
            "decimal",
            "boolean",
            "calendar_date",
            "numeric_date",
            "excluded"
        ]
    );
}
