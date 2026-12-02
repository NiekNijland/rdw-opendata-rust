//! Public-facing field names for RDW dataset `7ug8-2dtt`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/7ug8-2dtt.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `7ug8-2dtt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegisteredVehicleSpecialFeatureField {
    /// RDW field `kenteken`.
    LicensePlate,
    /// RDW field `bijzonderheid_volgnummer`.
    SequenceNumber,
    /// RDW field `bijzonderheid_code`.
    SpecialFeatureCode,
    /// RDW field `bijzonderheid_code_1`.
    SpecialFeatureDescription,
    /// RDW field `bijzonderheid_variabele_tekst`.
    VariableText,
    /// RDW field `bijzonderheid_eenheid`.
    Unit,
}

impl RegisteredVehicleSpecialFeatureField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::LicensePlate,
        Self::SequenceNumber,
        Self::SpecialFeatureCode,
        Self::SpecialFeatureDescription,
        Self::VariableText,
        Self::Unit,
    ];
}

impl Field for RegisteredVehicleSpecialFeatureField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::LicensePlate => "kenteken",
            Self::SequenceNumber => "bijzonderheid_volgnummer",
            Self::SpecialFeatureCode => "bijzonderheid_code",
            Self::SpecialFeatureDescription => "bijzonderheid_code_1",
            Self::VariableText => "bijzonderheid_variabele_tekst",
            Self::Unit => "bijzonderheid_eenheid",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::LicensePlate => "LicensePlate",
            Self::SequenceNumber => "SequenceNumber",
            Self::SpecialFeatureCode => "SpecialFeatureCode",
            Self::SpecialFeatureDescription => "SpecialFeatureDescription",
            Self::VariableText => "VariableText",
            Self::Unit => "Unit",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::LicensePlate => CastType::String,
            Self::SequenceNumber => CastType::Integer,
            Self::SpecialFeatureCode => CastType::Integer,
            Self::SpecialFeatureDescription => CastType::String,
            Self::VariableText => CastType::String,
            Self::Unit => CastType::String,
        }
    }
}
