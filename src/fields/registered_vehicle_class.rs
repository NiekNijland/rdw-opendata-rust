//! Public-facing field names for RDW dataset `kmfi-hrps`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/kmfi-hrps.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `kmfi-hrps`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegisteredVehicleClassField {
    /// RDW field `kenteken`.
    LicensePlate,
    /// RDW field `carrosserie_volgnummer`.
    BodyworkSequenceNumber,
    /// RDW field `carrosserie_klasse_volgnummer`.
    ClassSequenceNumber,
    /// RDW field `voertuigklasse`.
    VehicleClass,
    /// RDW field `voertuigklasse_omschrijving`.
    VehicleClassDescription,
}

impl RegisteredVehicleClassField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::LicensePlate,
        Self::BodyworkSequenceNumber,
        Self::ClassSequenceNumber,
        Self::VehicleClass,
        Self::VehicleClassDescription,
    ];
}

impl Field for RegisteredVehicleClassField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::LicensePlate => "kenteken",
            Self::BodyworkSequenceNumber => "carrosserie_volgnummer",
            Self::ClassSequenceNumber => "carrosserie_klasse_volgnummer",
            Self::VehicleClass => "voertuigklasse",
            Self::VehicleClassDescription => "voertuigklasse_omschrijving",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::LicensePlate => "LicensePlate",
            Self::BodyworkSequenceNumber => "BodyworkSequenceNumber",
            Self::ClassSequenceNumber => "ClassSequenceNumber",
            Self::VehicleClass => "VehicleClass",
            Self::VehicleClassDescription => "VehicleClassDescription",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::LicensePlate => CastType::String,
            Self::BodyworkSequenceNumber => CastType::String,
            Self::ClassSequenceNumber => CastType::String,
            Self::VehicleClass => CastType::String,
            Self::VehicleClassDescription => CastType::String,
        }
    }
}
