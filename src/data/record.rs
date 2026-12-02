use std::fmt::Debug;

use crate::schema::{CastType, DatasetSchema};

/// A raw Socrata row: field key to JSON value.
pub type Row = serde_json::Map<String, serde_json::Value>;

/// A generated field enum for one dataset.
///
/// Query builder methods take cases of this enum instead of Dutch strings.
pub trait Field: Copy + Debug + Send + Sync + 'static {
    /// The RDW field key sent to Socrata, for example `handelsbenaming`.
    fn rdw_key(self) -> &'static str;

    /// The enum variant name, for example `CommercialName`.
    fn name(self) -> &'static str;

    /// How values of this field are cast during hydration.
    fn cast_type(self) -> CastType;
}

/// A generated typed record for one dataset.
pub trait Record: Sized + Send + 'static {
    /// The field enum of the same dataset.
    type Field: Field;

    /// The static schema of the dataset.
    fn schema() -> &'static DatasetSchema;

    /// Builds the record from a raw Socrata row. Missing or malformed values become `None`.
    fn from_row(row: &Row) -> Self;
}
