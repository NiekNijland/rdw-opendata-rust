//! Typed record for RDW dataset `3xwf-ince`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/3xwf-ince.json` and re-run
//! `cargo xtask generate`.

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::RegisteredVehicleTrackSetField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor};

/// Typed record for RDW dataset `3xwf-ince`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisteredVehicleTrackSet {
    /// RDW field `kenteken`.
    pub license_plate: Option<String>,
    /// RDW field `rupsband_set_volgnr`.
    pub sequence_number: Option<i64>,
    /// RDW field `geremde_rupsband_indicator`.
    pub is_braked: Option<bool>,
    /// RDW field `aangedreven_rupsband_indicator`.
    pub is_driven: Option<bool>,
    /// RDW field `technisch_toelaatbaar_maximum`.
    pub technical_maximum_mass: Option<i64>,
    /// RDW field `technisch_toelaatbaar_maximum_1`.
    pub technical_maximum_mass_minimum: Option<i64>,
    /// RDW field `technisch_toelaatbaar_maximum_2`.
    pub technical_maximum_mass_maximum: Option<i64>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicleTrackSets,
    record: "RegisteredVehicleTrackSet",
    fields: &[
        FieldDescriptor {
            rdw_key: "kenteken",
            variant: "LicensePlate",
            property: "license_plate",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "rupsband_set_volgnr",
            variant: "SequenceNumber",
            property: "sequence_number",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "geremde_rupsband_indicator",
            variant: "IsBraked",
            property: "is_braked",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aangedreven_rupsband_indicator",
            variant: "IsDriven",
            property: "is_driven",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "technisch_toelaatbaar_maximum",
            variant: "TechnicalMaximumMass",
            property: "technical_maximum_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "technisch_toelaatbaar_maximum_1",
            variant: "TechnicalMaximumMassMinimum",
            property: "technical_maximum_mass_minimum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "technisch_toelaatbaar_maximum_2",
            variant: "TechnicalMaximumMassMaximum",
            property: "technical_maximum_mass_maximum",
            cast: CastType::Integer,
            vocabulary: None,
        },
    ],
};

impl Record for RegisteredVehicleTrackSet {
    type Field = RegisteredVehicleTrackSetField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    fn from_row(row: &Row) -> Self {
        Self {
            license_plate: cast::to_string(row.get("kenteken")),
            sequence_number: cast::to_integer(row.get("rupsband_set_volgnr")),
            is_braked: cast::to_boolean(row.get("geremde_rupsband_indicator")),
            is_driven: cast::to_boolean(row.get("aangedreven_rupsband_indicator")),
            technical_maximum_mass: cast::to_integer(row.get("technisch_toelaatbaar_maximum")),
            technical_maximum_mass_minimum: cast::to_integer(row.get("technisch_toelaatbaar_maximum_1")),
            technical_maximum_mass_maximum: cast::to_integer(row.get("technisch_toelaatbaar_maximum_2")),
        }
    }
}
