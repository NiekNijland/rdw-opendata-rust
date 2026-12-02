//! Static description of each dataset: fields, casts and value vocabularies.
//!
//! Use [`SchemaRegistry`] to reason about dataset shapes at runtime, for
//! example in an LLM driven natural language to SoQL pipeline.

mod cast_type;
mod dataset_schema;
mod field_descriptor;
mod registry;
mod vocabulary;

pub use cast_type::CastType;
pub use dataset_schema::DatasetSchema;
pub use field_descriptor::FieldDescriptor;
pub use registry::SchemaRegistry;
pub use vocabulary::ValueVocabulary;
