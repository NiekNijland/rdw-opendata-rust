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
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    /// Returns the field key of every non-internal column, in snapshot order.
    ///
    /// Socrata internal columns (names starting with `:`) are skipped.
    pub fn field_keys_for(&self, dataset_id: &str) -> Result<Vec<String>, GeneratorError> {
        let path = self.directory.join(format!("{dataset_id}.json"));
        if !path.is_file() {
            return Err(GeneratorError::SnapshotNotFound(path));
        }
        let contents =
            fs::read_to_string(&path).map_err(|_| GeneratorError::SnapshotInvalid(path.clone()))?;
        let payload: Value = serde_json::from_str(&contents)
            .map_err(|_| GeneratorError::SnapshotInvalid(path.clone()))?;
        let columns = payload
            .get("columns")
            .and_then(Value::as_array)
            .ok_or_else(|| GeneratorError::SnapshotInvalid(path.clone()))?;
        Ok(columns
            .iter()
            .filter_map(|column| column.get("fieldName").and_then(Value::as_str))
            .filter(|name| !name.starts_with(':'))
            .map(str::to_owned)
            .collect())
    }
}
