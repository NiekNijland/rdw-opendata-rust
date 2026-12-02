//! Public-facing field names for RDW dataset `vezc-m2t6`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/vezc-m2t6.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `vezc-m2t6`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegisteredVehicleBodyworkField {
    /// RDW field `kenteken`.
    LicensePlate,
    /// RDW field `carrosserie_volgnummer`.
    SequenceNumber,
    /// RDW field `carrosserietype`.
    BodyworkType,
    /// RDW field `type_carrosserie_europese_omschrijving`.
    EuropeanBodyworkDescription,
}

impl RegisteredVehicleBodyworkField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::LicensePlate,
        Self::SequenceNumber,
        Self::BodyworkType,
        Self::EuropeanBodyworkDescription,
    ];
}

impl Field for RegisteredVehicleBodyworkField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::LicensePlate => "kenteken",
            Self::SequenceNumber => "carrosserie_volgnummer",
            Self::BodyworkType => "carrosserietype",
            Self::EuropeanBodyworkDescription => "type_carrosserie_europese_omschrijving",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::LicensePlate => "LicensePlate",
            Self::SequenceNumber => "SequenceNumber",
            Self::BodyworkType => "BodyworkType",
            Self::EuropeanBodyworkDescription => "EuropeanBodyworkDescription",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::LicensePlate => CastType::String,
            Self::SequenceNumber => CastType::String,
            Self::BodyworkType => CastType::String,
            Self::EuropeanBodyworkDescription => CastType::String,
        }
    }
}
