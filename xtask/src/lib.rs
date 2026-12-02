//! Generator for the `rdw-opendata` field enums and typed records.
//!
//! The generator reads the curated per-dataset overrides in `schema/*.json`,
//! validates them against the checked-in RDW metadata snapshots in
//! `metadata/*.json`, and renders `src/fields/*.rs` and `src/records/*.rs`.
//! Generation fails loudly when RDW adds, removes or renames a field the
//! overrides have not accounted for.

mod error;
mod overrides;
mod render;
mod snapshot;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub use error::GeneratorError;
pub use overrides::{CastType, DatasetOverrides, FieldOverride, Vocabulary};
pub use snapshot::SchemaSnapshot;

/// A file the generator wants to exist, relative to the repository root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedFile {
    /// Path relative to the repository root, using forward slashes.
    pub path: String,
    /// Full file contents.
    pub contents: String,
}

/// Renders fields and records from overrides, after validating them against
/// the metadata snapshots.
#[derive(Debug, Clone)]
pub struct Generator {
    overrides_directory: PathBuf,
    snapshot: SchemaSnapshot,
}

impl Generator {
    /// Creates a generator reading overrides from `overrides_directory` and
    /// metadata snapshots from `metadata_directory`.
    #[must_use]
    pub fn new<O: Into<PathBuf>, M: Into<PathBuf>>(
        overrides_directory: O,
        metadata_directory: M,
    ) -> Self {
        Self {
            overrides_directory: overrides_directory.into(),
            snapshot: SchemaSnapshot::new(metadata_directory),
        }
    }

    /// Loads every dataset override file, sorted by record name.
    ///
    /// # Errors
    ///
    /// Returns an error when the directory or an override file is unreadable or invalid.
    pub fn load_overrides(&self) -> Result<Vec<DatasetOverrides>, GeneratorError> {
        let mut paths: Vec<PathBuf> = fs::read_dir(&self.overrides_directory)
            .map_err(|error| {
                GeneratorError::Io(self.overrides_directory.clone(), error.to_string())
            })?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
            .collect();
        paths.sort();
        let mut datasets = paths
            .iter()
            .map(|path| DatasetOverrides::load(path))
            .collect::<Result<Vec<_>, _>>()?;
        datasets.sort_by(|a, b| a.record.cmp(&b.record));
        Ok(datasets)
    }

    /// Validates every dataset against its snapshot and renders all files.
    ///
    /// # Errors
    ///
    /// Returns an error when loading fails or an override disagrees with its snapshot.
    pub fn generate(&self) -> Result<Vec<GeneratedFile>, GeneratorError> {
        let datasets = self.load_overrides()?;
        let mut files = Vec::new();
        for dataset in &datasets {
            self.assert_matches_snapshot(dataset)?;
            files.push(GeneratedFile {
                path: format!("src/fields/{}.rs", dataset.module_name()),
                contents: render::field_enum(dataset),
            });
            files.push(GeneratedFile {
                path: format!("src/records/{}.rs", dataset.module_name()),
                contents: render::record(dataset),
            });
        }
        files.push(GeneratedFile {
            path: "src/fields/mod.rs".to_owned(),
            contents: render::fields_mod(&datasets),
        });
        files.push(GeneratedFile {
            path: "src/records/mod.rs".to_owned(),
            contents: render::records_mod(&datasets),
        });
        Ok(files)
    }

    fn assert_matches_snapshot(&self, dataset: &DatasetOverrides) -> Result<(), GeneratorError> {
        let metadata_keys = self.snapshot.field_keys_for(&dataset.dataset_id)?;
        let override_keys: Vec<&str> = dataset
            .fields
            .iter()
            .map(|field| field.key.as_str())
            .collect();
        let missing_from_overrides: Vec<String> = metadata_keys
            .iter()
            .filter(|key| !override_keys.contains(&key.as_str()))
            .cloned()
            .collect();
        let missing_from_metadata: Vec<String> = override_keys
            .iter()
            .filter(|key| !metadata_keys.iter().any(|metadata| metadata == *key))
            .map(|key| (*key).to_owned())
            .collect();
        if missing_from_overrides.is_empty() && missing_from_metadata.is_empty() {
            return Ok(());
        }
        Err(GeneratorError::SchemaDrift {
            dataset_id: dataset.dataset_id.clone(),
            missing_from_overrides,
            missing_from_metadata,
        })
    }
}

/// Writes generated files below `root`, creating directories as needed.
///
/// # Errors
///
/// Returns an error when a directory cannot be created or a file cannot be written.
pub fn write_files(root: &Path, files: &[GeneratedFile]) -> io::Result<()> {
    for file in files {
        let path = root.join(&file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, &file.contents)?;
    }
    Ok(())
}
