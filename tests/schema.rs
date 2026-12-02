//! Port of `DatasetSchemaTest`, `SchemaRegistryTest`, `ValueVocabularyTest` and `DatasetRegistryTest`.
#![cfg(test)]

use rdw_opendata::schema::{
    CastType, DatasetSchema, FieldDescriptor, SchemaRegistry, ValueVocabulary,
};
use rdw_opendata::{DatasetId, DatasetRegistry, Error};

const fn descriptor(
    rdw_key: &'static str,
    variant: &'static str,
    property: &'static str,
) -> FieldDescriptor {
    FieldDescriptor {
        rdw_key,
        variant,
        property,
        cast: CastType::String,
        vocabulary: None,
    }
}

static DUPLICATE_KEY: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicles,
    record: "RegisteredVehicle",
    fields: &[
        descriptor("kenteken", "LicensePlate", "license_plate"),
        descriptor("kenteken", "AnotherCase", "another"),
    ],
};

static DUPLICATE_VARIANT: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicles,
    record: "RegisteredVehicle",
    fields: &[
        descriptor("kenteken", "LicensePlate", "license_plate"),
        descriptor("merk", "LicensePlate", "brand"),
    ],
};

#[test]
fn rejects_a_duplicate_rdw_key() {
    let error = DUPLICATE_KEY.validate().unwrap_err();

    assert!(matches!(error, Error::InvalidSchema(_)));
    assert!(error.to_string().contains("Duplicate rdwKey \"kenteken\""));
}

#[test]
fn rejects_a_duplicate_enum_case() {
    let error = DUPLICATE_VARIANT.validate().unwrap_err();

    assert!(
        error
            .to_string()
            .contains("Duplicate enumCase \"LicensePlate\"")
    );
}

#[test]
fn registers_all_ten_in_scope_datasets() {
    let registry = SchemaRegistry::new();

    for id in DatasetId::ALL {
        let schema = registry.get(id);
        assert_eq!(schema.dataset_id, id);
        assert_ne!(schema.fields.len(), 0);
        schema
            .validate()
            .expect("generated schemas have unique keys");
    }
    assert_eq!(SchemaRegistry::all().len(), 10);
}

#[test]
fn exposed_fields_drop_excluded_descriptors() {
    let schema = SchemaRegistry::new().get(DatasetId::RegisteredVehicles);

    let excluded = schema
        .fields
        .iter()
        .filter(|field| field.cast == CastType::Excluded)
        .count();
    let exposed: Vec<_> = schema.exposed_fields().collect();

    assert!(
        excluded > 0,
        "RegisteredVehicle has known legacy/url fields to exclude."
    );
    assert_eq!(exposed.len(), schema.fields.len() - excluded);
    assert!(exposed.iter().all(|field| field.cast != CastType::Excluded));
}

#[test]
fn canonical_english_names_match_the_plan() {
    let schema = SchemaRegistry::new().get(DatasetId::RegisteredVehicles);
    let variant = |key: &str| schema.find_by_rdw_key(key).map(|field| field.variant);

    assert_eq!(variant("handelsbenaming"), Some("CommercialName"));
    assert_eq!(variant("datum_tenaamstelling_dt"), Some("RegistrationDate"));
    assert_eq!(
        variant("datum_eerste_toelating_dt"),
        Some("FirstAdmissionDate")
    );
    assert_eq!(variant("tenaamstellen_mogelijk"), Some("CanBeTransferred"));
    assert_eq!(variant("vervaldatum_apk_dt"), Some("ApkExpiryDate"));
    assert_eq!(
        variant("openstaande_terugroepactie_indicator"),
        Some("HasOpenRecall")
    );
    assert_eq!(
        variant("code_toelichting_tellerstandoordeel"),
        Some("OdometerJudgementCode")
    );
    assert_eq!(
        schema.find_by_variant("Brand").map(|field| field.rdw_key),
        Some("merk")
    );
}

#[test]
fn registered_vehicles_exposes_vocabulary_metadata() {
    let schema = SchemaRegistry::new().get(DatasetId::RegisteredVehicles);

    let with_vocabulary: Vec<_> = schema.fields_with_vocabulary().collect();
    let variants: Vec<&str> = with_vocabulary.iter().map(|field| field.variant).collect();
    assert_eq!(
        variants,
        [
            "VehicleType",
            "Brand",
            "CommercialName",
            "PrimaryColor",
            "SecondaryColor"
        ]
    );

    let vocabulary = |variant: &str| {
        with_vocabulary
            .iter()
            .find(|field| field.variant == variant)
            .and_then(|field| field.vocabulary)
            .unwrap()
    };
    assert!(vocabulary("VehicleType").exhaustive);
    assert!(vocabulary("VehicleType").values.contains(&"Personenauto"));
    assert!(!vocabulary("Brand").exhaustive);
    assert!(vocabulary("Brand").values.contains(&"VOLKSWAGEN"));
    assert!(vocabulary("PrimaryColor").exhaustive);
    assert_eq!(
        vocabulary("PrimaryColor").values,
        vocabulary("SecondaryColor").values,
        "Color vocabulary must be identical on primary and secondary color fields."
    );
}

#[test]
fn vocabulary_closed_marks_exhaustive_true() {
    let vocabulary = ValueVocabulary::closed(&["a", "b", "c"]);

    assert!(vocabulary.exhaustive);
    assert_eq!(vocabulary.values, ["a", "b", "c"]);
}

#[test]
fn vocabulary_examples_marks_exhaustive_false() {
    let vocabulary = ValueVocabulary::examples(&["a", "b"]);

    assert!(!vocabulary.exhaustive);
    assert_eq!(vocabulary.values, ["a", "b"]);
}

#[test]
fn vocabulary_rejects_empty_values() {
    let error = ValueVocabulary::try_new(&[], true).unwrap_err();

    assert!(matches!(error, Error::InvalidSchema(_)));
}

#[test]
fn dataset_registry_registers_all_in_scope_datasets() {
    assert_eq!(DatasetRegistry::new().all().len(), 10);
}

#[test]
fn dataset_registry_looks_up_by_id() {
    let definition = DatasetRegistry::new().get(DatasetId::RegisteredVehicles);

    assert_eq!(definition.id, DatasetId::RegisteredVehicles);
    assert_eq!(definition.id.as_str(), "m9d7-ebf2");
    assert_eq!(definition.public_name, "registeredVehicles");
}

#[test]
fn dataset_registry_looks_up_by_public_name() {
    let definition = DatasetRegistry::new()
        .get_by_name("odometerJudgementExplanations")
        .unwrap();

    assert_eq!(definition.id, DatasetId::OdometerJudgementExplanations);
}

#[test]
fn dataset_registry_fails_for_an_unknown_public_name() {
    let error = DatasetRegistry::new()
        .get_by_name("nonExistent")
        .unwrap_err();

    assert_eq!(error, Error::DatasetNameNotFound("nonExistent".to_owned()));
    assert_eq!(
        error.to_string(),
        "No dataset registered with public name \"nonExistent\"."
    );
}

#[test]
fn dataset_ids_round_trip_through_their_socrata_id() {
    for id in DatasetId::ALL {
        assert_eq!(DatasetId::from_id(id.as_str()).unwrap(), id);
        assert_eq!(id.to_string(), id.as_str());
    }
    assert_eq!(
        DatasetId::from_id("zzzz-zzzz").unwrap_err(),
        Error::DatasetIdNotFound("zzzz-zzzz".to_owned())
    );
}
