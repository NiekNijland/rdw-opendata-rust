#![doc = include_str!("../README.md")]

mod client;
mod config;
pub mod data;
mod datasets;
mod error;
#[rustfmt::skip]
pub mod fields;
pub mod query;
#[rustfmt::skip]
pub mod records;
mod rdw;
mod relations;
pub mod schema;
#[cfg(feature = "testing")]
pub mod testing;
mod transport;

pub use client::SocrataClient;
pub use config::Configuration;
pub use data::{Field, FieldValue, Record, Row};
pub use datasets::{DatasetDefinition, DatasetId, DatasetRegistry};
pub use error::{Error, Result};
pub use query::{Operator, QueryBuilder, RecordIter, SoqlParams, SortDirection, Value};
pub use rdw::Rdw;
pub use relations::Relations;
pub use transport::{HttpRequest, HttpResponse, HttpTransport, ReqwestTransport, TransportFuture};

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
