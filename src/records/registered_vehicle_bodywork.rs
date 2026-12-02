//! Typed record for RDW dataset `vezc-m2t6`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/vezc-m2t6.json` and re-run
//! `cargo xtask generate`.

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::RegisteredVehicleBodyworkField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor};

/// Typed record for RDW dataset `vezc-m2t6`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisteredVehicleBodywork {
    /// RDW field `kenteken`.
    pub license_plate: Option<String>,
    /// RDW field `carrosserie_volgnummer`.
    pub sequence_number: Option<String>,
    /// RDW field `carrosserietype`.
    pub bodywork_type: Option<String>,
    /// RDW field `type_carrosserie_europese_omschrijving`.
    pub european_bodywork_description: Option<String>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicleBodyworks,
    record: "RegisteredVehicleBodywork",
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
            rdw_key: "carrosserietype",
            variant: "BodyworkType",
            property: "bodywork_type",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "type_carrosserie_europese_omschrijving",
            variant: "EuropeanBodyworkDescription",
            property: "european_bodywork_description",
            cast: CastType::String,
            vocabulary: None,
        },
    ],
};

impl Record for RegisteredVehicleBodywork {
    type Field = RegisteredVehicleBodyworkField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    fn from_row(row: &Row) -> Self {
        Self {
            license_plate: cast::to_string(row.get("kenteken")),
            sequence_number: cast::to_string(row.get("carrosserie_volgnummer")),
            bodywork_type: cast::to_string(row.get("carrosserietype")),
            european_bodywork_description: cast::to_string(row.get("type_carrosserie_europese_omschrijving")),
        }
    }
}
