//! Pure transformation of single raw RDW values into their public form.
//!
//! Dates are parsed with exact formats and normalized to midnight UTC.
//! Decimals stay as strings to avoid silent precision loss. Booleans accept
//! the canonical `Ja`/`Nee` pair RDW uses for binary indicators; anything
//! else becomes `None` so unexpected vocabularies surface as "unknown"
//! rather than being coerced to `false`.

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;

use crate::schema::CastType;

/// A cast value of any type, as returned by [`QueryBuilder::pluck`](crate::QueryBuilder::pluck).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    /// Missing, empty or uncastable.
    Null,
    /// A string or decimal.
    String(String),
    /// An integer.
    Integer(i64),
    /// A `Ja`/`Nee` indicator.
    Boolean(bool),
    /// A calendar date at midnight UTC.
    Date(DateTime<Utc>),
}

/// Casts a raw value according to `cast`. Null and empty strings are always [`FieldValue::Null`].
pub fn cast(cast: CastType, raw: Option<&Value>) -> FieldValue {
    match cast {
        CastType::String | CastType::Decimal => {
            to_string(raw).map_or(FieldValue::Null, FieldValue::String)
        }
        CastType::Integer => to_integer(raw).map_or(FieldValue::Null, FieldValue::Integer),
        CastType::Boolean => to_boolean(raw).map_or(FieldValue::Null, FieldValue::Boolean),
        CastType::CalendarDate => to_calendar_date(raw).map_or(FieldValue::Null, FieldValue::Date),
        CastType::NumericDate => to_numeric_date(raw).map_or(FieldValue::Null, FieldValue::Date),
        CastType::Excluded => FieldValue::Null,
    }
}

fn is_missing(raw: Option<&Value>) -> bool {
    match raw {
        None | Some(Value::Null) => true,
        Some(Value::String(text)) => text.is_empty(),
        Some(_) => false,
    }
}

fn scalar_text(raw: &Value) -> Option<String> {
    match raw {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(true) => Some("1".to_owned()),
        Value::Bool(false) => Some(String::new()),
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}

/// Casts to a string. Scalars are stringified, arrays and objects become `None`.
pub fn to_string(raw: Option<&Value>) -> Option<String> {
    if is_missing(raw) {
        return None;
    }
    raw.and_then(scalar_text)
}

/// Casts to an integer. Numeric strings and floats are truncated, anything else becomes `None`.
#[must_use]
pub fn to_integer(raw: Option<&Value>) -> Option<i64> {
    if is_missing(raw) {
        return None;
    }
    match raw? {
        Value::Number(number) => number.as_i64().or_else(|| {
            number
                .as_f64()
                .filter(|float| float.is_finite())
                .map(truncate_float)
        }),
        Value::String(text) => {
            let trimmed = text.trim_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
            trimmed.parse::<i64>().ok().or_else(|| {
                trimmed
                    .parse::<f64>()
                    .ok()
                    .filter(|float| float.is_finite())
                    .map(truncate_float)
            })
        }
        _ => None,
    }
}

/// Casts the `Ja`/`Nee` pair (case-insensitive) to a boolean.
#[must_use]
pub fn to_boolean(raw: Option<&Value>) -> Option<bool> {
    if is_missing(raw) {
        return None;
    }
    match scalar_text(raw?)?.to_ascii_lowercase().as_str() {
        "ja" => Some(true),
        "nee" => Some(false),
        _ => None,
    }
}

/// Casts a Socrata `calendar_date` to midnight UTC.
///
/// The value arrives as `2024-05-16` or `2024-05-16T00:00:00.000`. Only the
/// first ten characters matter. Anything that is not an exact `Y-m-d`,
/// including out-of-range days such as `2024-02-30`, becomes `None`.
#[must_use]
pub fn to_calendar_date(raw: Option<&Value>) -> Option<DateTime<Utc>> {
    if is_missing(raw) {
        return None;
    }
    let text = scalar_text(raw?)?;
    let date_part = text.get(..10)?;
    let bytes = date_part.as_bytes();
    let shape_matches = bytes.iter().enumerate().all(|(index, byte)| match index {
        4 | 7 => *byte == b'-',
        _ => byte.is_ascii_digit(),
    });
    if !shape_matches {
        return None;
    }
    midnight_utc(
        date_part.get(..4)?.parse().ok()?,
        date_part.get(5..7)?.parse().ok()?,
        date_part.get(8..10)?.parse().ok()?,
    )
}

/// Casts an eight digit `YYYYMMDD` value to midnight UTC.
#[must_use]
pub fn to_numeric_date(raw: Option<&Value>) -> Option<DateTime<Utc>> {
    if is_missing(raw) {
        return None;
    }
    let text = scalar_text(raw?)?;
    if text.len() != 8 || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    midnight_utc(
        text.get(..4)?.parse().ok()?,
        text.get(4..6)?.parse().ok()?,
        text.get(6..8)?.parse().ok()?,
    )
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "float to integer truncation toward zero, saturating, is the documented cast"
)]
const fn truncate_float(float: f64) -> i64 {
    float as i64
}

fn midnight_utc(year: i32, month: u32, day: u32) -> Option<DateTime<Utc>> {
    Some(
        NaiveDate::from_ymd_opt(year, month, day)?
            .and_hms_opt(0, 0, 0)?
            .and_utc(),
    )
}
