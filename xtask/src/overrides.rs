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

    pub(crate) fn rust_type(self) -> &'static str {
        match self {
            Self::String | Self::Decimal => "Option<String>",
            Self::Integer => "Option<i64>",
            Self::Boolean => "Option<bool>",
            Self::CalendarDate | Self::NumericDate => "Option<DateTime<Utc>>",
            Self::Excluded => "Option<String>",
        }
    }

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
    /// Dutch snake_case RDW field name.
    pub key: String,
    /// PascalCase enum variant name.
    pub variant: String,
    /// snake_case record property name.
    pub property: String,
    /// Cast applied during hydration.
    pub cast: CastType,
    /// Optional vocabulary.
    pub vocabulary: Option<Vocabulary>,
}

impl FieldOverride {
    /// Whether the field is part of the public API.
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
    pub fn load(path: &Path) -> Result<Self, GeneratorError> {
        let invalid =
            |reason: &str| GeneratorError::InvalidOverrides(path.to_path_buf(), reason.to_owned());
        let contents = fs::read_to_string(path)
            .map_err(|error| GeneratorError::Io(path.to_path_buf(), error.to_string()))?;
        let payload: Value =
            serde_json::from_str(&contents).map_err(|error| invalid(&error.to_string()))?;
        let text = |value: &Value, key: &str| -> Result<String, GeneratorError> {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| invalid(&format!("missing string \"{key}\"")))
        };

        let mut fields = Vec::new();
        let raw_fields = payload
            .get("fields")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("missing \"fields\" list"))?;
        for raw in raw_fields {
            let cast_name = text(raw, "cast")?;
            let cast = CastType::parse(&cast_name)
                .ok_or_else(|| invalid(&format!("unknown cast \"{cast_name}\"")))?;
            let vocabulary = match raw.get("vocabulary") {
                None | Some(Value::Null) => None,
                Some(vocabulary) => {
                    let values: Vec<String> = vocabulary
                        .get("values")
                        .and_then(Value::as_array)
                        .ok_or_else(|| invalid("vocabulary needs \"values\""))?
                        .iter()
                        .filter_map(|value| value.as_str().map(str::to_owned))
                        .collect();
                    if values.is_empty() {
                        return Err(invalid("vocabulary requires at least one value"));
                    }
                    Some(Vocabulary {
                        exhaustive: vocabulary
                            .get("exhaustive")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                        values,
                    })
                }
            };
            fields.push(FieldOverride {
                key: text(raw, "key")?,
                variant: text(raw, "variant")?,
                property: text(raw, "property")?,
                cast,
                vocabulary,
            });
        }

        let dataset = Self {
            dataset_id: text(&payload, "dataset_id")?,
            dataset_variant: text(&payload, "dataset_variant")?,
            record: text(&payload, "record")?,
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
            for (seen, label, value) in [
                (&mut keys, "key", &field.key),
                (&mut variants, "variant", &field.variant),
                (&mut properties, "property", &field.property),
            ] {
                if !seen.insert(value.clone()) {
                    return Err(GeneratorError::InvalidOverrides(
                        path.to_path_buf(),
                        format!(
                            "duplicate {label} \"{value}\" in dataset \"{}\"",
                            self.dataset_id
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Fields that are part of the public API.
    pub fn exposed_fields(&self) -> impl Iterator<Item = &FieldOverride> {
        self.fields.iter().filter(|field| field.is_exposed())
    }

    /// snake_case module name shared by the field enum and the record file.
    pub fn module_name(&self) -> String {
        snake_case(&self.record)
    }

    /// Name of the generated field enum.
    pub fn field_enum_name(&self) -> String {
        format!("{}Field", self.record)
    }
}

/// Converts `PascalCase` or `camelCase` to `snake_case`.
pub fn snake_case(value: &str) -> String {
    let characters: Vec<char> = value.chars().collect();
    let mut result = String::new();
    for (index, character) in characters.iter().enumerate() {
        if character.is_uppercase()
            && index > 0
            && (characters[index - 1].is_lowercase() || characters[index - 1].is_ascii_digit())
        {
            result.push('_');
        }
        result.extend(character.to_lowercase());
    }
    result
}
