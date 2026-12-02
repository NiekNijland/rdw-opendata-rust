//! Typed record for RDW dataset `2ba7-embk`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/2ba7-embk.json` and re-run
//! `cargo xtask generate`.

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::RegisteredVehicleSubcategoryField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor};

/// Typed record for RDW dataset `2ba7-embk`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisteredVehicleSubcategory {
    /// RDW field `kenteken`.
    pub license_plate: Option<String>,
    /// RDW field `subcategorie_voertuig_volgnummer`.
    pub sequence_number: Option<i64>,
    /// RDW field `subcategorie_voertuig_europees`.
    pub european_subcategory: Option<String>,
    /// RDW field `subcategorie_voertuig_europees_omschrijving`.
    pub european_subcategory_description: Option<String>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicleSubcategories,
    record: "RegisteredVehicleSubcategory",
    fields: &[
        FieldDescriptor {
            rdw_key: "kenteken",
            variant: "LicensePlate",
            property: "license_plate",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "subcategorie_voertuig_volgnummer",
            variant: "SequenceNumber",
            property: "sequence_number",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "subcategorie_voertuig_europees",
            variant: "EuropeanSubcategory",
            property: "european_subcategory",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "subcategorie_voertuig_europees_omschrijving",
            variant: "EuropeanSubcategoryDescription",
            property: "european_subcategory_description",
            cast: CastType::String,
            vocabulary: None,
        },
    ],
};

impl Record for RegisteredVehicleSubcategory {
    type Field = RegisteredVehicleSubcategoryField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    fn from_row(row: &Row) -> Self {
        Self {
            license_plate: cast::to_string(row.get("kenteken")),
            sequence_number: cast::to_integer(row.get("subcategorie_voertuig_volgnummer")),
            european_subcategory: cast::to_string(row.get("subcategorie_voertuig_europees")),
            european_subcategory_description: cast::to_string(row.get("subcategorie_voertuig_europees_omschrijving")),
        }
    }
}
