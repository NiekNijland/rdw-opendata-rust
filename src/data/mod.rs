//! Raw rows, value casting and the traits that tie records to their fields.

pub mod cast;
mod record;

pub use cast::FieldValue;
pub use record::{Field, Record, Row};
