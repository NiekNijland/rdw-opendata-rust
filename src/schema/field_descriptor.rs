use super::{CastType, ValueVocabulary};

/// Maps a single RDW field to its public-facing representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldDescriptor {
    /// The Dutch `snake_case` field name, for example `handelsbenaming`.
    pub rdw_key: &'static str,
    /// The `PascalCase` field enum variant, for example `CommercialName`.
    pub variant: &'static str,
    /// The `snake_case` record property, for example `commercial_name`.
    pub property: &'static str,
    /// How the raw payload value is transformed during hydration.
    pub cast: CastType,
    /// Optional accepted or example values. Carries no runtime enforcement.
    pub vocabulary: Option<ValueVocabulary>,
}

impl FieldDescriptor {
    /// Whether the field is part of the public API.
    #[must_use]
    pub const fn is_exposed(&self) -> bool {
        !matches!(self.cast, CastType::Excluded)
    }
}
