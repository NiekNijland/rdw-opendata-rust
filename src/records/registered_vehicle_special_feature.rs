//! Typed record for RDW dataset `7ug8-2dtt`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/7ug8-2dtt.json` and re-run
//! `cargo xtask generate`.

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::RegisteredVehicleSpecialFeatureField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor};

/// Typed record for RDW dataset `7ug8-2dtt`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisteredVehicleSpecialFeature {
    /// RDW field `kenteken`.
    pub license_plate: Option<String>,
    /// RDW field `bijzonderheid_volgnummer`.
    pub sequence_number: Option<i64>,
    /// RDW field `bijzonderheid_code`.
    pub special_feature_code: Option<i64>,
    /// RDW field `bijzonderheid_code_1`.
    pub special_feature_description: Option<String>,
    /// RDW field `bijzonderheid_variabele_tekst`.
    pub variable_text: Option<String>,
    /// RDW field `bijzonderheid_eenheid`.
    pub unit: Option<String>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicleSpecialFeatures,
    record: "RegisteredVehicleSpecialFeature",
    fields: &[
        FieldDescriptor {
            rdw_key: "kenteken",
            variant: "LicensePlate",
            property: "license_plate",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "bijzonderheid_volgnummer",
            variant: "SequenceNumber",
            property: "sequence_number",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "bijzonderheid_code",
            variant: "SpecialFeatureCode",
            property: "special_feature_code",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "bijzonderheid_code_1",
            variant: "SpecialFeatureDescription",
            property: "special_feature_description",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "bijzonderheid_variabele_tekst",
            variant: "VariableText",
            property: "variable_text",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "bijzonderheid_eenheid",
            variant: "Unit",
            property: "unit",
            cast: CastType::String,
            vocabulary: None,
        },
    ],
};

impl Record for RegisteredVehicleSpecialFeature {
    type Field = RegisteredVehicleSpecialFeatureField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    fn from_row(row: &Row) -> Self {
        Self {
            license_plate: cast::to_string(row.get("kenteken")),
            sequence_number: cast::to_integer(row.get("bijzonderheid_volgnummer")),
            special_feature_code: cast::to_integer(row.get("bijzonderheid_code")),
            special_feature_description: cast::to_string(row.get("bijzonderheid_code_1")),
            variable_text: cast::to_string(row.get("bijzonderheid_variabele_tekst")),
            unit: cast::to_string(row.get("bijzonderheid_eenheid")),
        }
    }
}
