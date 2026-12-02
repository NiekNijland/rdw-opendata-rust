use crate::error::{Error, Result};

/// Optional vocabulary attached to a [`FieldDescriptor`](super::FieldDescriptor).
///
/// Lets consumers discover the values a field accepts without a round trip
/// to the live API. The library never enforces a vocabulary while hydrating:
/// RDW occasionally introduces new values and a strict cast would turn that
/// into a crash. `exhaustive` is a hint, not a contract.
///
/// ```
/// use rdw_opendata::schema::ValueVocabulary;
///
/// let colors = ValueVocabulary::closed(&["WIT", "ZWART"]);
/// assert!(colors.exhaustive);
/// let brands = ValueVocabulary::examples(&["VOLKSWAGEN", "TOYOTA"]);
/// assert!(!brands.exhaustive);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValueVocabulary {
    /// Non-empty list of values.
    pub values: &'static [&'static str],
    /// `true` when `values` is the complete known set, `false` when it is a
    /// representative sample of an open value space.
    pub exhaustive: bool,
}

impl ValueVocabulary {
    /// Marks `values` as the complete, known list for a field.
    ///
    /// # Panics
    ///
    /// Fails to compile in const context, or panics at runtime, when
    /// `values` is empty.
    #[must_use]
    pub const fn closed(values: &'static [&'static str]) -> Self {
        assert!(
            !values.is_empty(),
            "ValueVocabulary requires at least one value."
        );
        Self {
            values,
            exhaustive: true,
        }
    }

    /// Marks `values` as a representative sample of an open value space.
    ///
    /// # Panics
    ///
    /// Fails to compile in const context, or panics at runtime, when
    /// `values` is empty.
    #[must_use]
    pub const fn examples(values: &'static [&'static str]) -> Self {
        assert!(
            !values.is_empty(),
            "ValueVocabulary requires at least one value."
        );
        Self {
            values,
            exhaustive: false,
        }
    }

    /// Fallible constructor for values that are not known at compile time.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidSchema`] when `values` is empty.
    pub fn try_new(values: &'static [&'static str], exhaustive: bool) -> Result<Self> {
        if values.is_empty() {
            return Err(Error::InvalidSchema(
                "ValueVocabulary requires at least one value.".to_owned(),
            ));
        }
        Ok(Self { values, exhaustive })
    }
}
