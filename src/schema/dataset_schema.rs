use std::collections::HashSet;

use super::FieldDescriptor;
use crate::datasets::DatasetId;
use crate::error::{Error, Result};

/// The full curated field map for a dataset.
///
/// A schema lists every metadata field once. Fields with
/// [`CastType::Excluded`](super::CastType::Excluded) are intentionally hidden
/// from the public API but still tracked so generation can fail loudly when
/// RDW introduces an unrecognized field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatasetSchema {
    /// The dataset this schema describes.
    pub dataset_id: DatasetId,
    /// Name of the record struct.
    pub record: &'static str,
    /// Every field in the dataset.
    pub fields: &'static [FieldDescriptor],
}

impl DatasetSchema {
    /// Fields that are part of the public API.
    pub fn exposed_fields(&self) -> impl Iterator<Item = &'static FieldDescriptor> + use<> {
        self.fields.iter().filter(|field| field.is_exposed())
    }

    /// Exposed fields that carry an explicit vocabulary.
    pub fn fields_with_vocabulary(&self) -> impl Iterator<Item = &'static FieldDescriptor> + use<> {
        self.exposed_fields()
            .filter(|field| field.vocabulary.is_some())
    }

    /// Finds a field by its RDW key.
    #[must_use]
    pub fn find_by_rdw_key(&self, rdw_key: &str) -> Option<&'static FieldDescriptor> {
        self.fields.iter().find(|field| field.rdw_key == rdw_key)
    }

    /// Finds a field by its enum variant name.
    #[must_use]
    pub fn find_by_variant(&self, variant: &str) -> Option<&'static FieldDescriptor> {
        self.fields.iter().find(|field| field.variant == variant)
    }

    /// Checks that no RDW key or variant name appears twice.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidSchema`] when a key or variant is duplicated.
    pub fn validate(&self) -> Result<()> {
        let mut keys = HashSet::new();
        let mut variants = HashSet::new();
        for field in self.fields {
            if !keys.insert(field.rdw_key) {
                return Err(Error::InvalidSchema(format!(
                    "Duplicate rdwKey \"{}\" in dataset \"{}\".",
                    field.rdw_key,
                    self.dataset_id.as_str()
                )));
            }
            if !variants.insert(field.variant) {
                return Err(Error::InvalidSchema(format!(
                    "Duplicate enumCase \"{}\" in dataset \"{}\".",
                    field.variant,
                    self.dataset_id.as_str()
                )));
            }
        }
        Ok(())
    }
}
