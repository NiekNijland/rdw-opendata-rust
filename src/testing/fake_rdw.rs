use std::ops::Deref;
use std::sync::Arc;

use serde_json::Value;

use super::{FakeTransport, RecordedRequest};
use crate::config::Configuration;
use crate::datasets::DatasetId;
use crate::error::Error;
use crate::rdw::Rdw;
use crate::transport::HttpTransport;

/// Test double for [`Rdw`], backed by a [`FakeTransport`].
///
/// It dereferences to [`Rdw`], so every typed method works unchanged. Seed
/// rows per dataset, simulate failures and assert on recorded requests.
///
/// ```
/// use rdw_opendata::DatasetId;
/// use rdw_opendata::fields::RegisteredVehicleField;
/// use rdw_opendata::testing::FakeRdw;
/// use serde_json::json;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), rdw_opendata::Error> {
/// let rdw = FakeRdw::new().with_registered_vehicles([
///     json!({"kenteken": "AB123C", "merk": "HONDA", "handelsbenaming": "CBR600RR"}),
/// ]);
///
/// let record = rdw
///     .registered_vehicles()
///     .where_eq(RegisteredVehicleField::Brand, "HONDA")
///     .first()
///     .await?
///     .expect("seeded row");
/// assert_eq!(record.license_plate.as_deref(), Some("AB123C"));
///
/// rdw.fail_with(DatasetId::RegisteredVehicles);
/// assert!(rdw.registered_vehicles().get().await.is_err());
/// rdw.clear_failure(DatasetId::RegisteredVehicles);
///
/// assert_eq!(rdw.recorded_requests()[0].dataset, "m9d7-ebf2");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct FakeRdw {
    rdw: Rdw,
    transport: Arc<FakeTransport>,
}

impl Default for FakeRdw {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for FakeRdw {
    type Target = Rdw;

    fn deref(&self) -> &Rdw {
        &self.rdw
    }
}

impl FakeRdw {
    /// Creates a fake with no seeded rows.
    #[must_use]
    pub fn new() -> Self {
        let transport = Arc::new(FakeTransport::new());
        let shared: Arc<dyn HttpTransport> = Arc::<FakeTransport>::clone(&transport);
        let rdw = Rdw::with_transport(Configuration::default(), shared);
        Self { rdw, transport }
    }

    /// Seeds raw Socrata rows (RDW field keys) for a dataset.
    ///
    /// Values that are not JSON objects are ignored.
    #[must_use]
    pub fn with_rows<S: IntoIterator<Item = Value>>(self, dataset: DatasetId, rows: S) -> Self {
        self.transport.set_rows(
            dataset.as_str(),
            rows.into_iter()
                .filter_map(|row| match row {
                    Value::Object(row) => Some(row),
                    _ => None,
                })
                .collect(),
        );
        self
    }

    /// Seeds rows for the registered vehicles dataset.
    #[must_use]
    pub fn with_registered_vehicles<S: IntoIterator<Item = Value>>(self, rows: S) -> Self {
        self.with_rows(DatasetId::RegisteredVehicles, rows)
    }

    /// Seeds rows for the registered vehicle fuels dataset.
    #[must_use]
    pub fn with_registered_vehicle_fuels<S: IntoIterator<Item = Value>>(self, rows: S) -> Self {
        self.with_rows(DatasetId::RegisteredVehicleFuels, rows)
    }

    /// Makes queries against a dataset fail with an HTTP 500 until cleared.
    pub fn fail_with(&self, dataset: DatasetId) {
        self.fail_with_error(
            dataset,
            Error::Http {
                status: 500,
                body: Some("Faked RDW failure.".to_owned()),
            },
        );
    }

    /// Makes queries against a dataset fail with a specific error until cleared.
    pub fn fail_with_error(&self, dataset: DatasetId, error: Error) {
        self.transport.fail_with(dataset.as_str(), error);
    }

    /// Stops failing queries against a dataset.
    pub fn clear_failure(&self, dataset: DatasetId) {
        self.transport.clear_failure(dataset.as_str());
    }

    /// Every request served so far, for assertions.
    #[must_use]
    pub fn recorded_requests(&self) -> Vec<RecordedRequest> {
        self.transport.recorded_requests()
    }
}
