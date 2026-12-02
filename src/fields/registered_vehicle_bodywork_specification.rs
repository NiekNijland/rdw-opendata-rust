//! Public-facing field names for RDW dataset `jhie-znh9`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/jhie-znh9.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `jhie-znh9`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegisteredVehicleBodyworkSpecificationField {
    /// RDW field `kenteken`.
    LicensePlate,
    /// RDW field `carrosserie_volgnummer`.
    SequenceNumber,
    /// RDW field `carrosserie_voertuig_nummer_code_volgnummer`.
    BodyworkCodeSequenceNumber,
    /// RDW field `carrosseriecode`.
    BodyworkCode,
    /// RDW field `carrosserie_voertuig_nummer_europese_omschrijving`.
    EuropeanBodyworkCodeDescription,
}

impl RegisteredVehicleBodyworkSpecificationField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::LicensePlate,
        Self::SequenceNumber,
        Self::BodyworkCodeSequenceNumber,
        Self::BodyworkCode,
        Self::EuropeanBodyworkCodeDescription,
    ];
}

impl Field for RegisteredVehicleBodyworkSpecificationField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::LicensePlate => "kenteken",
            Self::SequenceNumber => "carrosserie_volgnummer",
            Self::BodyworkCodeSequenceNumber => "carrosserie_voertuig_nummer_code_volgnummer",
            Self::BodyworkCode => "carrosseriecode",
            Self::EuropeanBodyworkCodeDescription => "carrosserie_voertuig_nummer_europese_omschrijving",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::LicensePlate => "LicensePlate",
            Self::SequenceNumber => "SequenceNumber",
            Self::BodyworkCodeSequenceNumber => "BodyworkCodeSequenceNumber",
            Self::BodyworkCode => "BodyworkCode",
            Self::EuropeanBodyworkCodeDescription => "EuropeanBodyworkCodeDescription",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::LicensePlate => CastType::String,
            Self::SequenceNumber => CastType::String,
            Self::BodyworkCodeSequenceNumber => CastType::String,
            Self::BodyworkCode => CastType::String,
            Self::EuropeanBodyworkCodeDescription => CastType::String,
        }
    }
}
