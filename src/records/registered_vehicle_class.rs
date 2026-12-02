//! Typed record for RDW dataset `kmfi-hrps`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/kmfi-hrps.json` and re-run
//! `cargo xtask generate`.

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::RegisteredVehicleClassField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor};

/// Typed record for RDW dataset `kmfi-hrps`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisteredVehicleClass {
    /// RDW field `kenteken`.
    pub license_plate: Option<String>,
    /// RDW field `carrosserie_volgnummer`.
    pub bodywork_sequence_number: Option<String>,
    /// RDW field `carrosserie_klasse_volgnummer`.
    pub class_sequence_number: Option<String>,
    /// RDW field `voertuigklasse`.
    pub vehicle_class: Option<String>,
    /// RDW field `voertuigklasse_omschrijving`.
    pub vehicle_class_description: Option<String>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicleClasses,
    record: "RegisteredVehicleClass",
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
            variant: "BodyworkSequenceNumber",
            property: "bodywork_sequence_number",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "carrosserie_klasse_volgnummer",
            variant: "ClassSequenceNumber",
            property: "class_sequence_number",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "voertuigklasse",
            variant: "VehicleClass",
            property: "vehicle_class",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "voertuigklasse_omschrijving",
            variant: "VehicleClassDescription",
            property: "vehicle_class_description",
            cast: CastType::String,
            vocabulary: None,
        },
    ],
};

impl Record for RegisteredVehicleClass {
    type Field = RegisteredVehicleClassField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    fn from_row(row: &Row) -> Self {
        Self {
            license_plate: cast::to_string(row.get("kenteken")),
            bodywork_sequence_number: cast::to_string(row.get("carrosserie_volgnummer")),
            class_sequence_number: cast::to_string(row.get("carrosserie_klasse_volgnummer")),
            vehicle_class: cast::to_string(row.get("voertuigklasse")),
            vehicle_class_description: cast::to_string(row.get("voertuigklasse_omschrijving")),
        }
    }
}
