//! Public-facing field names for RDW dataset `jqs4-4kvw`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/jqs4-4kvw.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `jqs4-4kvw`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OdometerJudgementExplanationField {
    /// RDW field `code_toelichting_tellerstandoordeel`.
    OdometerJudgementCode,
    /// RDW field `toelichting_tellerstandoordeel`.
    OdometerJudgementDescription,
}

impl OdometerJudgementExplanationField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::OdometerJudgementCode,
        Self::OdometerJudgementDescription,
    ];
}

impl Field for OdometerJudgementExplanationField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::OdometerJudgementCode => "code_toelichting_tellerstandoordeel",
            Self::OdometerJudgementDescription => "toelichting_tellerstandoordeel",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::OdometerJudgementCode => "OdometerJudgementCode",
            Self::OdometerJudgementDescription => "OdometerJudgementDescription",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::OdometerJudgementCode => CastType::String,
            Self::OdometerJudgementDescription => CastType::String,
        }
    }
}
