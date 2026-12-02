//! Typed record for RDW dataset `jhie-znh9`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/jhie-znh9.json` and re-run
//! `cargo xtask generate`.

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::RegisteredVehicleBodyworkSpecificationField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor};

/// Typed record for RDW dataset `jhie-znh9`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisteredVehicleBodyworkSpecification {
    /// RDW field `kenteken`.
    pub license_plate: Option<String>,
    /// RDW field `carrosserie_volgnummer`.
    pub sequence_number: Option<String>,
    /// RDW field `carrosserie_voertuig_nummer_code_volgnummer`.
    pub bodywork_code_sequence_number: Option<String>,
    /// RDW field `carrosseriecode`.
    pub bodywork_code: Option<String>,
    /// RDW field `carrosserie_voertuig_nummer_europese_omschrijving`.
    pub european_bodywork_code_description: Option<String>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicleBodyworkSpecifications,
    record: "RegisteredVehicleBodyworkSpecification",
    fields: &[
        FieldDescriptor {
            rdw_key: "kenteken",
            variant: "LicensePlate",
            property: "license_plate",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "carrosserie_volgnummer",
            variant: "SequenceNumber",
            property: "sequence_number",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "carrosserie_voertuig_nummer_code_volgnummer",
            variant: "BodyworkCodeSequenceNumber",
            property: "bodywork_code_sequence_number",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "carrosseriecode",
            variant: "BodyworkCode",
            property: "bodywork_code",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "carrosserie_voertuig_nummer_europese_omschrijving",
            variant: "EuropeanBodyworkCodeDescription",
            property: "european_bodywork_code_description",
            cast: CastType::String,
            vocabulary: None,
        },
    ],
};

impl Record for RegisteredVehicleBodyworkSpecification {
    type Field = RegisteredVehicleBodyworkSpecificationField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    fn from_row(row: &Row) -> Self {
        Self {
            license_plate: cast::to_string(row.get("kenteken")),
            sequence_number: cast::to_string(row.get("carrosserie_volgnummer")),
            bodywork_code_sequence_number: cast::to_string(row.get("carrosserie_voertuig_nummer_code_volgnummer")),
            bodywork_code: cast::to_string(row.get("carrosseriecode")),
            european_bodywork_code_description: cast::to_string(row.get("carrosserie_voertuig_nummer_europese_omschrijving")),
        }
    }
}
