//! Public-facing field names for RDW dataset `3huj-srit`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/3huj-srit.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `3huj-srit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegisteredVehicleAxleField {
    /// RDW field `kenteken`.
    LicensePlate,
    /// RDW field `as_nummer`.
    AxleNumber,
    /// RDW field `aantal_assen`.
    AxleCount,
    /// RDW field `aangedreven_as`.
    IsDriven,
    /// RDW field `hefas`.
    IsLiftAxle,
    /// RDW field `plaatscode_as`.
    AxlePositionCode,
    /// RDW field `spoorbreedte`.
    TrackWidth,
    /// RDW field `weggedrag_code`.
    RoadHandlingCode,
    /// RDW field `wettelijk_toegestane_maximum_aslast`.
    LegalMaximumAxleLoad,
    /// RDW field `technisch_toegestane_maximum_aslast`.
    TechnicalMaximumAxleLoad,
    /// RDW field `geremde_as_indicator`.
    IsBraked,
    /// RDW field `afstand_tot_volgende_as_voertuig`.
    DistanceToNextAxle,
    /// RDW field `afstand_tot_volgende_as_voertuig_minimum`.
    DistanceToNextAxleMinimum,
    /// RDW field `afstand_tot_volgende_as_voertuig_maximum`.
    DistanceToNextAxleMaximum,
    /// RDW field `maximum_last_as_technisch_maximum`.
    TechnicalMaximumAxleLoadUpper,
    /// RDW field `maximum_last_as_technisch_minimum`.
    TechnicalMaximumAxleLoadLower,
}

impl RegisteredVehicleAxleField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::LicensePlate,
        Self::AxleNumber,
        Self::AxleCount,
        Self::IsDriven,
        Self::IsLiftAxle,
        Self::AxlePositionCode,
        Self::TrackWidth,
        Self::RoadHandlingCode,
        Self::LegalMaximumAxleLoad,
        Self::TechnicalMaximumAxleLoad,
        Self::IsBraked,
        Self::DistanceToNextAxle,
        Self::DistanceToNextAxleMinimum,
        Self::DistanceToNextAxleMaximum,
        Self::TechnicalMaximumAxleLoadUpper,
        Self::TechnicalMaximumAxleLoadLower,
    ];
}

impl Field for RegisteredVehicleAxleField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::LicensePlate => "kenteken",
            Self::AxleNumber => "as_nummer",
            Self::AxleCount => "aantal_assen",
            Self::IsDriven => "aangedreven_as",
            Self::IsLiftAxle => "hefas",
            Self::AxlePositionCode => "plaatscode_as",
            Self::TrackWidth => "spoorbreedte",
            Self::RoadHandlingCode => "weggedrag_code",
            Self::LegalMaximumAxleLoad => "wettelijk_toegestane_maximum_aslast",
            Self::TechnicalMaximumAxleLoad => "technisch_toegestane_maximum_aslast",
            Self::IsBraked => "geremde_as_indicator",
            Self::DistanceToNextAxle => "afstand_tot_volgende_as_voertuig",
            Self::DistanceToNextAxleMinimum => "afstand_tot_volgende_as_voertuig_minimum",
            Self::DistanceToNextAxleMaximum => "afstand_tot_volgende_as_voertuig_maximum",
            Self::TechnicalMaximumAxleLoadUpper => "maximum_last_as_technisch_maximum",
            Self::TechnicalMaximumAxleLoadLower => "maximum_last_as_technisch_minimum",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::LicensePlate => "LicensePlate",
            Self::AxleNumber => "AxleNumber",
            Self::AxleCount => "AxleCount",
            Self::IsDriven => "IsDriven",
            Self::IsLiftAxle => "IsLiftAxle",
            Self::AxlePositionCode => "AxlePositionCode",
            Self::TrackWidth => "TrackWidth",
            Self::RoadHandlingCode => "RoadHandlingCode",
            Self::LegalMaximumAxleLoad => "LegalMaximumAxleLoad",
            Self::TechnicalMaximumAxleLoad => "TechnicalMaximumAxleLoad",
            Self::IsBraked => "IsBraked",
            Self::DistanceToNextAxle => "DistanceToNextAxle",
            Self::DistanceToNextAxleMinimum => "DistanceToNextAxleMinimum",
            Self::DistanceToNextAxleMaximum => "DistanceToNextAxleMaximum",
            Self::TechnicalMaximumAxleLoadUpper => "TechnicalMaximumAxleLoadUpper",
            Self::TechnicalMaximumAxleLoadLower => "TechnicalMaximumAxleLoadLower",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::LicensePlate => CastType::String,
            Self::AxleNumber => CastType::Integer,
            Self::AxleCount => CastType::Integer,
            Self::IsDriven => CastType::Boolean,
            Self::IsLiftAxle => CastType::Boolean,
            Self::AxlePositionCode => CastType::String,
            Self::TrackWidth => CastType::Integer,
            Self::RoadHandlingCode => CastType::String,
            Self::LegalMaximumAxleLoad => CastType::Integer,
            Self::TechnicalMaximumAxleLoad => CastType::Integer,
            Self::IsBraked => CastType::Boolean,
            Self::DistanceToNextAxle => CastType::Integer,
            Self::DistanceToNextAxleMinimum => CastType::Integer,
            Self::DistanceToNextAxleMaximum => CastType::Integer,
            Self::TechnicalMaximumAxleLoadUpper => CastType::Integer,
            Self::TechnicalMaximumAxleLoadLower => CastType::Integer,
        }
    }
}
