use std::fmt;
use std::str::FromStr;

use crate::error::Error;

/// A comparison operator accepted by [`QueryBuilder::where_op`](super::QueryBuilder::where_op).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    /// `=`
    Equal,
    /// `!=`
    NotEqual,
    /// `<>`
    NotEqualAlt,
    /// `<`
    LessThan,
    /// `<=`
    LessThanOrEqual,
    /// `>`
    GreaterThan,
    /// `>=`
    GreaterThanOrEqual,
    /// `LIKE`
    Like,
    /// `NOT LIKE`
    NotLike,
}

impl Operator {
    /// The SoQL spelling of the operator.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Equal => "=",
            Self::NotEqual => "!=",
            Self::NotEqualAlt => "<>",
            Self::LessThan => "<",
            Self::LessThanOrEqual => "<=",
            Self::GreaterThan => ">",
            Self::GreaterThanOrEqual => ">=",
            Self::Like => "LIKE",
            Self::NotLike => "NOT LIKE",
        }
    }

    const ALLOWED: &'static str = "=, !=, <>, <, <=, >, >=, LIKE, NOT LIKE";
}

impl fmt::Display for Operator {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Operator {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(match text {
            "=" => Self::Equal,
            "!=" => Self::NotEqual,
            "<>" => Self::NotEqualAlt,
            "<" => Self::LessThan,
            "<=" => Self::LessThanOrEqual,
            ">" => Self::GreaterThan,
            ">=" => Self::GreaterThanOrEqual,
            "LIKE" => Self::Like,
            "NOT LIKE" => Self::NotLike,
            other => {
                return Err(Error::InvalidQuery(format!(
                    "Operator \"{other}\" is not allowed; use one of: {}.",
                    Self::ALLOWED
                )));
            }
        })
    }
}
