//! Typed record for RDW dataset `jqs4-4kvw`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/jqs4-4kvw.json` and re-run
//! `cargo xtask generate`.

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::OdometerJudgementExplanationField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor};

/// Typed record for RDW dataset `jqs4-4kvw`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OdometerJudgementExplanation {
    /// RDW field `code_toelichting_tellerstandoordeel`.
    pub odometer_judgement_code: Option<String>,
    /// RDW field `toelichting_tellerstandoordeel`.
    pub odometer_judgement_description: Option<String>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::OdometerJudgementExplanations,
    record: "OdometerJudgementExplanation",
    fields: &[
        FieldDescriptor {
            rdw_key: "code_toelichting_tellerstandoordeel",
            variant: "OdometerJudgementCode",
            property: "odometer_judgement_code",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "toelichting_tellerstandoordeel",
            variant: "OdometerJudgementDescription",
            property: "odometer_judgement_description",
            cast: CastType::String,
            vocabulary: None,
        },
    ],
};

impl Record for OdometerJudgementExplanation {
    type Field = OdometerJudgementExplanationField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    fn from_row(row: &Row) -> Self {
        Self {
            odometer_judgement_code: cast::to_string(row.get("code_toelichting_tellerstandoordeel")),
            odometer_judgement_description: cast::to_string(row.get("toelichting_tellerstandoordeel")),
        }
    }
}
