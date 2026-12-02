use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use crate::error::GeneratorError;

/// Reads a checked-in RDW metadata snapshot and exposes its field list.
#[derive(Debug, Clone)]
pub struct SchemaSnapshot {
    directory: PathBuf,
}

impl SchemaSnapshot {
    /// Creates a snapshot reader for `directory`.
    #[must_use]
    pub fn new<P: Into<PathBuf>>(directory: P) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    /// Returns the field key of every non-internal column, in snapshot order.
    ///
    /// Socrata internal columns (names starting with `:`) are skipped.
    ///
    /// # Errors
    ///
    /// Returns an error when the snapshot is missing, unreadable or malformed.
    pub fn field_keys_for(&self, dataset_id: &str) -> Result<Vec<String>, GeneratorError> {
        let path = self.directory.join(format!("{dataset_id}.json"));
        if !path.is_file() {
            return Err(GeneratorError::SnapshotNotFound(path));
        }
        let contents = fs::read_to_string(&path)
            .map_err(|error| GeneratorError::SnapshotInvalid(path.clone(), error.to_string()))?;
        let payload: Value = serde_json::from_str(&contents)
            .map_err(|error| GeneratorError::SnapshotInvalid(path.clone(), error.to_string()))?;
        let columns = payload
            .get("columns")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                GeneratorError::SnapshotInvalid(path.clone(), "missing \"columns\" list".to_owned())
            })?;
        Ok(columns
            .iter()
            .filter_map(|column| column.get("fieldName").and_then(Value::as_str))
            .filter(|name| !name.starts_with(':'))
            .map(str::to_owned)
            .collect())
    }
}
