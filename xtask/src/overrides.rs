//! Curated per-dataset field overrides loaded from `schema/*.json`.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::error::GeneratorError;

/// How a raw RDW value is transformed before it reaches the consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastType {
    /// Text.
    String,
    /// 64-bit integer.
    Integer,
    /// Decimal number kept as text to avoid precision loss.
    Decimal,
    /// `Ja` / `Nee` indicator.
    Boolean,
    /// `YYYY-MM-DD` or `YYYY-MM-DDT00:00:00.000` calendar date.
    CalendarDate,
    /// `YYYYMMDD` date.
    NumericDate,
    /// Tracked but hidden from the public API.
    Excluded,
}

impl CastType {
    fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "string" => Self::String,
            "integer" => Self::Integer,
            "decimal" => Self::Decimal,
            "boolean" => Self::Boolean,
            "calendar_date" => Self::CalendarDate,
            "numeric_date" => Self::NumericDate,
            "excluded" => Self::Excluded,
            _ => return None,
        })
    }

    /// Name of the matching `CastType` variant in the main crate.
    #[must_use]
    pub(crate) fn variant(self) -> &'static str {
        match self {
            Self::String => "String",
            Self::Integer => "Integer",
            Self::Decimal => "Decimal",
            Self::Boolean => "Boolean",
            Self::CalendarDate => "CalendarDate",
            Self::NumericDate => "NumericDate",
            Self::Excluded => "Excluded",
        }
    }

    /// Rust type of the generated record property.
    #[must_use]
    pub(crate) fn rust_type(self) -> &'static str {
        match self {
            Self::String | Self::Decimal | Self::Excluded => "Option<String>",
            Self::Integer => "Option<i64>",
            Self::Boolean => "Option<bool>",
            Self::CalendarDate | Self::NumericDate => "Option<DateTime<Utc>>",
        }
    }

    /// Whether the cast produces a `DateTime<Utc>`.
    #[must_use]
    pub(crate) fn is_date(self) -> bool {
        matches!(self, Self::CalendarDate | Self::NumericDate)
    }
}

/// Optional list of accepted or example values for a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vocabulary {
    /// `true` when the list is the complete known set.
    pub exhaustive: bool,
    /// Non-empty list of values.
    pub values: Vec<String>,
}

/// Maps a single RDW field to its public representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldOverride {
    /// Dutch `snake_case` RDW field name.
    pub key: String,
    /// `PascalCase` enum variant name.
    pub variant: String,
    /// `snake_case` record property name.
    pub property: String,
    /// Cast applied during hydration.
    pub cast: CastType,
    /// Optional vocabulary.
    pub vocabulary: Option<Vocabulary>,
}

impl FieldOverride {
    /// Whether the field is part of the public API.
    #[must_use]
    pub fn is_exposed(&self) -> bool {
        self.cast != CastType::Excluded
    }
}

/// The curated field map for one dataset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetOverrides {
    /// Socrata dataset id.
    pub dataset_id: String,
    /// `DatasetId` variant name in the crate.
    pub dataset_variant: String,
    /// Record struct name.
    pub record: String,
    /// Every field in the dataset, exposed or excluded.
    pub fields: Vec<FieldOverride>,
}

impl DatasetOverrides {
    /// Reads and validates one override file.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be read, is not valid JSON, or
    /// violates the override schema.
    pub fn load(path: &Path) -> Result<Self, GeneratorError> {
        let contents = fs::read_to_string(path)
            .map_err(|error| GeneratorError::Io(path.to_path_buf(), error.to_string()))?;
        let payload: Value =
            serde_json::from_str(&contents).map_err(|error| invalid(path, &error.to_string()))?;
        let fields = payload
            .get("fields")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid(path, "missing \"fields\" list"))?
            .iter()
            .map(|raw| parse_field(path, raw))
            .collect::<Result<Vec<_>, _>>()?;

        let dataset = Self {
            dataset_id: text(path, &payload, "dataset_id")?,
            dataset_variant: text(path, &payload, "dataset_variant")?,
            record: text(path, &payload, "record")?,
            fields,
        };
        dataset.assert_unique(path)?;
        Ok(dataset)
    }

    fn assert_unique(&self, path: &Path) -> Result<(), GeneratorError> {
        let mut keys = HashSet::new();
        let mut variants = HashSet::new();
        let mut properties = HashSet::new();
        for field in &self.fields {
            let duplicate = if !keys.insert(&field.key) {
                Some(("key", &field.key))
            } else if !variants.insert(&field.variant) {
                Some(("variant", &field.variant))
            } else if !properties.insert(&field.property) {
                Some(("property", &field.property))
            } else {
                None
            };
            if let Some((label, value)) = duplicate {
                return Err(invalid(
                    path,
                    &format!(
                        "duplicate {label} \"{value}\" in dataset \"{}\"",
                        self.dataset_id
                    ),
                ));
            }
        }
        Ok(())
    }

    /// Fields that are part of the public API.
    pub fn exposed_fields(&self) -> impl Iterator<Item = &FieldOverride> {
        self.fields.iter().filter(|field| field.is_exposed())
    }

    /// `snake_case` module name shared by the field enum and the record file.
    #[must_use]
    pub fn module_name(&self) -> String {
        snake_case(&self.record)
    }

    /// Name of the generated field enum.
    #[must_use]
    pub fn field_enum_name(&self) -> String {
        format!("{}Field", self.record)
    }
}

fn invalid(path: &Path, reason: &str) -> GeneratorError {
    GeneratorError::InvalidOverrides(path.to_path_buf(), reason.to_owned())
}

fn text(path: &Path, value: &Value, key: &str) -> Result<String, GeneratorError> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| invalid(path, &format!("missing string \"{key}\"")))
}

fn parse_field(path: &Path, raw: &Value) -> Result<FieldOverride, GeneratorError> {
    let cast_name = text(path, raw, "cast")?;
    let cast = CastType::parse(&cast_name)
        .ok_or_else(|| invalid(path, &format!("unknown cast \"{cast_name}\"")))?;
    let vocabulary = match raw.get("vocabulary") {
        None | Some(Value::Null) => None,
        Some(vocabulary) => Some(parse_vocabulary(path, vocabulary)?),
    };
    Ok(FieldOverride {
        key: text(path, raw, "key")?,
        variant: text(path, raw, "variant")?,
        property: text(path, raw, "property")?,
        cast,
        vocabulary,
    })
}

fn parse_vocabulary(path: &Path, vocabulary: &Value) -> Result<Vocabulary, GeneratorError> {
    let values: Vec<String> = vocabulary
        .get("values")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid(path, "vocabulary needs \"values\""))?
        .iter()
        .filter_map(|value| value.as_str().map(str::to_owned))
        .collect();
    if values.is_empty() {
        return Err(invalid(path, "vocabulary requires at least one value"));
    }
    Ok(Vocabulary {
        exhaustive: vocabulary
            .get("exhaustive")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        values,
    })
}

/// Converts `PascalCase` or `camelCase` to `snake_case`.
#[must_use]
pub(crate) fn snake_case(value: &str) -> String {
    let mut result = String::new();
    let mut previous: Option<char> = None;
    for character in value.chars() {
        if character.is_uppercase()
            && previous.is_some_and(|before| before.is_lowercase() || before.is_ascii_digit())
        {
            result.push('_');
        }
        result.extend(character.to_lowercase());
        previous = Some(character);
    }
    result
}
