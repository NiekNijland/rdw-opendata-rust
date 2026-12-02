//! Typed record for RDW dataset `3huj-srit`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/3huj-srit.json` and re-run
//! `cargo xtask generate`.

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::RegisteredVehicleAxleField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor};

/// Typed record for RDW dataset `3huj-srit`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisteredVehicleAxle {
    /// RDW field `kenteken`.
    pub license_plate: Option<String>,
    /// RDW field `as_nummer`.
    pub axle_number: Option<i64>,
    /// RDW field `aantal_assen`.
    pub axle_count: Option<i64>,
    /// RDW field `aangedreven_as`.
    pub is_driven: Option<bool>,
    /// RDW field `hefas`.
    pub is_lift_axle: Option<bool>,
    /// RDW field `plaatscode_as`.
    pub axle_position_code: Option<String>,
    /// RDW field `spoorbreedte`.
    pub track_width: Option<i64>,
    /// RDW field `weggedrag_code`.
    pub road_handling_code: Option<String>,
    /// RDW field `wettelijk_toegestane_maximum_aslast`.
    pub legal_maximum_axle_load: Option<i64>,
    /// RDW field `technisch_toegestane_maximum_aslast`.
    pub technical_maximum_axle_load: Option<i64>,
    /// RDW field `geremde_as_indicator`.
    pub is_braked: Option<bool>,
    /// RDW field `afstand_tot_volgende_as_voertuig`.
    pub distance_to_next_axle: Option<i64>,
    /// RDW field `afstand_tot_volgende_as_voertuig_minimum`.
    pub distance_to_next_axle_minimum: Option<i64>,
    /// RDW field `afstand_tot_volgende_as_voertuig_maximum`.
    pub distance_to_next_axle_maximum: Option<i64>,
    /// RDW field `maximum_last_as_technisch_maximum`.
    pub technical_maximum_axle_load_upper: Option<i64>,
    /// RDW field `maximum_last_as_technisch_minimum`.
    pub technical_maximum_axle_load_lower: Option<i64>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicleAxles,
    record: "RegisteredVehicleAxle",
    fields: &[
        FieldDescriptor {
            rdw_key: "kenteken",
            variant: "LicensePlate",
            property: "license_plate",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "as_nummer",
            variant: "AxleNumber",
            property: "axle_number",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aantal_assen",
            variant: "AxleCount",
            property: "axle_count",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aangedreven_as",
            variant: "IsDriven",
            property: "is_driven",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "hefas",
            variant: "IsLiftAxle",
            property: "is_lift_axle",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "plaatscode_as",
            variant: "AxlePositionCode",
            property: "axle_position_code",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "spoorbreedte",
            variant: "TrackWidth",
            property: "track_width",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "weggedrag_code",
            variant: "RoadHandlingCode",
            property: "road_handling_code",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "wettelijk_toegestane_maximum_aslast",
            variant: "LegalMaximumAxleLoad",
            property: "legal_maximum_axle_load",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "technisch_toegestane_maximum_aslast",
            variant: "TechnicalMaximumAxleLoad",
            property: "technical_maximum_axle_load",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "geremde_as_indicator",
            variant: "IsBraked",
            property: "is_braked",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "afstand_tot_volgende_as_voertuig",
            variant: "DistanceToNextAxle",
            property: "distance_to_next_axle",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "afstand_tot_volgende_as_voertuig_minimum",
            variant: "DistanceToNextAxleMinimum",
            property: "distance_to_next_axle_minimum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "afstand_tot_volgende_as_voertuig_maximum",
            variant: "DistanceToNextAxleMaximum",
            property: "distance_to_next_axle_maximum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximum_last_as_technisch_maximum",
            variant: "TechnicalMaximumAxleLoadUpper",
            property: "technical_maximum_axle_load_upper",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximum_last_as_technisch_minimum",
            variant: "TechnicalMaximumAxleLoadLower",
            property: "technical_maximum_axle_load_lower",
            cast: CastType::Integer,
            vocabulary: None,
        },
    ],
};

impl Record for RegisteredVehicleAxle {
    type Field = RegisteredVehicleAxleField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    fn from_row(row: &Row) -> Self {
        Self {
            license_plate: cast::to_string(row.get("kenteken")),
            axle_number: cast::to_integer(row.get("as_nummer")),
            axle_count: cast::to_integer(row.get("aantal_assen")),
            is_driven: cast::to_boolean(row.get("aangedreven_as")),
            is_lift_axle: cast::to_boolean(row.get("hefas")),
            axle_position_code: cast::to_string(row.get("plaatscode_as")),
            track_width: cast::to_integer(row.get("spoorbreedte")),
            road_handling_code: cast::to_string(row.get("weggedrag_code")),
            legal_maximum_axle_load: cast::to_integer(row.get("wettelijk_toegestane_maximum_aslast")),
            technical_maximum_axle_load: cast::to_integer(row.get("technisch_toegestane_maximum_aslast")),
            is_braked: cast::to_boolean(row.get("geremde_as_indicator")),
            distance_to_next_axle: cast::to_integer(row.get("afstand_tot_volgende_as_voertuig")),
            distance_to_next_axle_minimum: cast::to_integer(row.get("afstand_tot_volgende_as_voertuig_minimum")),
            distance_to_next_axle_maximum: cast::to_integer(row.get("afstand_tot_volgende_as_voertuig_maximum")),
            technical_maximum_axle_load_upper: cast::to_integer(row.get("maximum_last_as_technisch_maximum")),
            technical_maximum_axle_load_lower: cast::to_integer(row.get("maximum_last_as_technisch_minimum")),
        }
    }
}
