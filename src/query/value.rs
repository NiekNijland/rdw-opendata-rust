use chrono::{DateTime, TimeZone, Utc};

/// A literal that can be compared against a field.
///
/// Built with `.into()` from strings, integers, floats, booleans and chrono
/// date times. Booleans become `'Ja'` / `'Nee'` on boolean typed fields and
/// `true` / `false` elsewhere. Date times in any time zone are normalized to
/// UTC and serialized as Socrata datetime literals.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A string, quoted and escaped.
    String(String),
    /// An integer, emitted verbatim.
    Integer(i128),
    /// A finite float, emitted verbatim.
    Float(f64),
    /// A boolean.
    Boolean(bool),
    /// A point in time, serialized in UTC.
    DateTime(DateTime<Utc>),
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&String> for Value {
    fn from(value: &String) -> Self {
        Self::String(value.clone())
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

impl From<f64> for Value {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<f32> for Value {
    fn from(value: f32) -> Self {
        Self::Float(f64::from(value))
    }
}

macro_rules! integer_value {
    ($($type:ty),*) => {$(
        impl From<$type> for Value {
            fn from(value: $type) -> Self {
                Self::Integer(i128::from(value))
            }
        }
    )*};
}

integer_value!(i8, i16, i32, i64, u8, u16, u32, u64);

impl<Tz: TimeZone> From<DateTime<Tz>> for Value {
    fn from(value: DateTime<Tz>) -> Self {
        Self::DateTime(value.with_timezone(&Utc))
    }
}
