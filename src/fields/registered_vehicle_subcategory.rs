//! Public-facing field names for RDW dataset `2ba7-embk`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/2ba7-embk.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `2ba7-embk`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegisteredVehicleSubcategoryField {
    /// RDW field `kenteken`.
    LicensePlate,
    /// RDW field `subcategorie_voertuig_volgnummer`.
    SequenceNumber,
    /// RDW field `subcategorie_voertuig_europees`.
    EuropeanSubcategory,
    /// RDW field `subcategorie_voertuig_europees_omschrijving`.
    EuropeanSubcategoryDescription,
}

impl RegisteredVehicleSubcategoryField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::LicensePlate,
        Self::SequenceNumber,
        Self::EuropeanSubcategory,
        Self::EuropeanSubcategoryDescription,
    ];
}

impl Field for RegisteredVehicleSubcategoryField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::LicensePlate => "kenteken",
            Self::SequenceNumber => "subcategorie_voertuig_volgnummer",
            Self::EuropeanSubcategory => "subcategorie_voertuig_europees",
            Self::EuropeanSubcategoryDescription => "subcategorie_voertuig_europees_omschrijving",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::LicensePlate => "LicensePlate",
            Self::SequenceNumber => "SequenceNumber",
            Self::EuropeanSubcategory => "EuropeanSubcategory",
            Self::EuropeanSubcategoryDescription => "EuropeanSubcategoryDescription",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::LicensePlate => CastType::String,
            Self::SequenceNumber => CastType::Integer,
            Self::EuropeanSubcategory => CastType::String,
            Self::EuropeanSubcategoryDescription => CastType::String,
        }
    }
}
