/// How an RDW field is transformed before it reaches the consumer.
///
/// Decimals stay as strings by design to avoid silent precision loss.
/// Excluded fields are intentionally hidden from the public API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CastType {
    /// Text.
    String,
    /// 64-bit integer.
    Integer,
    /// Decimal number kept as text.
    Decimal,
    /// `Ja` / `Nee` indicator.
    Boolean,
    /// `YYYY-MM-DD` or `YYYY-MM-DDT00:00:00.000` calendar date, at midnight UTC.
    CalendarDate,
    /// `YYYYMMDD` date, at midnight UTC.
    NumericDate,
    /// Tracked in the schema but hidden from the public API.
    Excluded,
}

impl CastType {
    /// Every cast type.
    pub const ALL: [Self; 7] = [
        Self::String,
        Self::Integer,
        Self::Decimal,
        Self::Boolean,
        Self::CalendarDate,
        Self::NumericDate,
        Self::Excluded,
    ];

    /// The `snake_case` name used in the schema override files.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Integer => "integer",
            Self::Decimal => "decimal",
            Self::Boolean => "boolean",
            Self::CalendarDate => "calendar_date",
            Self::NumericDate => "numeric_date",
            Self::Excluded => "excluded",
        }
    }
}
