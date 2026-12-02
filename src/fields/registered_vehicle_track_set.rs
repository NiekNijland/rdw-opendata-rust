//! Public-facing field names for RDW dataset `3xwf-ince`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/3xwf-ince.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `3xwf-ince`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegisteredVehicleTrackSetField {
    /// RDW field `kenteken`.
    LicensePlate,
    /// RDW field `rupsband_set_volgnr`.
    SequenceNumber,
    /// RDW field `geremde_rupsband_indicator`.
    IsBraked,
    /// RDW field `aangedreven_rupsband_indicator`.
    IsDriven,
    /// RDW field `technisch_toelaatbaar_maximum`.
    TechnicalMaximumMass,
    /// RDW field `technisch_toelaatbaar_maximum_1`.
    TechnicalMaximumMassMinimum,
    /// RDW field `technisch_toelaatbaar_maximum_2`.
    TechnicalMaximumMassMaximum,
}

impl RegisteredVehicleTrackSetField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::LicensePlate,
        Self::SequenceNumber,
        Self::IsBraked,
        Self::IsDriven,
        Self::TechnicalMaximumMass,
        Self::TechnicalMaximumMassMinimum,
        Self::TechnicalMaximumMassMaximum,
    ];
}

impl Field for RegisteredVehicleTrackSetField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::LicensePlate => "kenteken",
            Self::SequenceNumber => "rupsband_set_volgnr",
            Self::IsBraked => "geremde_rupsband_indicator",
            Self::IsDriven => "aangedreven_rupsband_indicator",
            Self::TechnicalMaximumMass => "technisch_toelaatbaar_maximum",
            Self::TechnicalMaximumMassMinimum => "technisch_toelaatbaar_maximum_1",
            Self::TechnicalMaximumMassMaximum => "technisch_toelaatbaar_maximum_2",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::LicensePlate => "LicensePlate",
            Self::SequenceNumber => "SequenceNumber",
            Self::IsBraked => "IsBraked",
            Self::IsDriven => "IsDriven",
            Self::TechnicalMaximumMass => "TechnicalMaximumMass",
            Self::TechnicalMaximumMassMinimum => "TechnicalMaximumMassMinimum",
            Self::TechnicalMaximumMassMaximum => "TechnicalMaximumMassMaximum",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::LicensePlate => CastType::String,
            Self::SequenceNumber => CastType::Integer,
            Self::IsBraked => CastType::Boolean,
            Self::IsDriven => CastType::Boolean,
            Self::TechnicalMaximumMass => CastType::Integer,
            Self::TechnicalMaximumMassMinimum => CastType::Integer,
            Self::TechnicalMaximumMassMaximum => CastType::Integer,
        }
    }
}
