use std::fmt;
use std::path::PathBuf;

/// Everything that can go wrong while generating.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeneratorError {
    /// The RDW metadata and the overrides disagree about a dataset's fields.
    SchemaDrift {
        /// Socrata dataset id, for example `m9d7-ebf2`.
        dataset_id: String,
        /// Fields RDW exposes that no override claims.
        missing_from_overrides: Vec<String>,
        /// Fields an override claims that RDW no longer exposes.
        missing_from_metadata: Vec<String>,
    },
    /// A metadata snapshot file does not exist.
    SnapshotNotFound(PathBuf),
    /// A metadata snapshot file exists but is unreadable or malformed.
    SnapshotInvalid(PathBuf, String),
    /// An override file is malformed.
    InvalidOverrides(PathBuf, String),
    /// A file could not be read.
    Io(PathBuf, String),
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SchemaDrift {
                dataset_id,
                missing_from_overrides,
                missing_from_metadata,
            } => {
                write!(f, "Schema drift for dataset \"{dataset_id}\":")?;
                if !missing_from_overrides.is_empty() {
                    write!(
                        f,
                        "\n  - fields present in RDW metadata but not in overrides: {}",
                        missing_from_overrides.join(", ")
                    )?;
                }
                if !missing_from_metadata.is_empty() {
                    write!(
                        f,
                        "\n  - fields present in overrides but not in RDW metadata: {}",
                        missing_from_metadata.join(", ")
                    )?;
                }
                Ok(())
            }
            Self::SnapshotNotFound(path) => {
                write!(f, "Metadata snapshot not found at \"{}\".", path.display())
            }
            Self::SnapshotInvalid(path, reason) => {
                write!(
                    f,
                    "Invalid metadata snapshot at \"{}\": {reason}",
                    path.display()
                )
            }
            Self::InvalidOverrides(path, reason) => {
                write!(f, "Invalid overrides at \"{}\": {reason}", path.display())
            }
            Self::Io(path, reason) => {
                write!(f, "Unable to read \"{}\": {reason}", path.display())
            }
        }
    }
}

impl std::error::Error for GeneratorError {}
