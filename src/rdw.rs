//! The public entry point.

use std::sync::Arc;

use crate::client::SocrataClient;
use crate::config::Configuration;
use crate::data::{Record, Row};
use crate::datasets::{DatasetId, DatasetRegistry};
use crate::error::Result;
use crate::query::{QueryBuilder, SoqlParams};
use crate::records::{
    OdometerJudgementExplanation, RegisteredVehicle, RegisteredVehicleAxle,
    RegisteredVehicleBodywork, RegisteredVehicleBodyworkSpecification, RegisteredVehicleClass,
    RegisteredVehicleFuel, RegisteredVehicleSpecialFeature, RegisteredVehicleSubcategory,
    RegisteredVehicleTrackSet,
};
use crate::relations::Relations;
use crate::resilience::Stats;
use crate::schema::SchemaRegistry;
use crate::transport::HttpTransport;

/// Public entry point of the crate.
///
/// Create it with an optional [`Configuration`] (app token, timeout, user
/// agent) and call one of the dataset methods to obtain a typed
/// [`QueryBuilder`]. Raw row and metadata fetches are exposed for advanced
/// use cases the typed API does not cover.
///
/// ```no_run
/// use rdw_opendata::Rdw;
/// use rdw_opendata::fields::RegisteredVehicleField;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), rdw_opendata::Error> {
/// let rdw = Rdw::new();
/// let vehicle = rdw
///     .registered_vehicles()
///     .where_eq(RegisteredVehicleField::LicensePlate, "6ZNS30")
///     .first()
///     .await?;
/// println!("{:?}", vehicle.and_then(|vehicle| vehicle.brand));
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Rdw {
    client: Arc<SocrataClient>,
    datasets: DatasetRegistry,
    schemas: SchemaRegistry,
}

impl Default for Rdw {
    fn default() -> Self {
        Self::new()
    }
}

impl Rdw {
    /// Creates a client with the default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::with_configuration(Configuration::default())
    }

    /// Creates a client with the given configuration and the default reqwest transport.
    #[must_use]
    pub fn with_configuration(configuration: Configuration) -> Self {
        Self::from_client(SocrataClient::new(configuration))
    }

    /// Creates a client with a custom [`HttpTransport`].
    pub fn with_transport(configuration: Configuration, transport: Arc<dyn HttpTransport>) -> Self {
        Self::from_client(SocrataClient::with_transport(configuration, transport))
    }

    /// Creates a client around a pre-built [`SocrataClient`].
    #[must_use]
    pub fn from_client(client: SocrataClient) -> Self {
        Self {
            client: Arc::new(client),
            datasets: DatasetRegistry::new(),
            schemas: SchemaRegistry::new(),
        }
    }

    /// The configuration in use.
    #[must_use]
    pub fn configuration(&self) -> &Configuration {
        self.client.configuration()
    }

    /// The dataset registry.
    #[must_use]
    pub fn datasets(&self) -> &DatasetRegistry {
        &self.datasets
    }

    /// The schema registry.
    #[must_use]
    pub fn schemas(&self) -> &SchemaRegistry {
        &self.schemas
    }

    /// The underlying Socrata client.
    #[must_use]
    pub fn http(&self) -> &Arc<SocrataClient> {
        &self.client
    }

    /// Request statistics of the underlying client.
    #[must_use]
    pub fn stats(&self) -> Stats {
        self.client.stats()
    }

    /// Resets the statistics, which also restarts the request window.
    pub fn reset_stats(&self) {
        self.client.reset_stats();
    }

    /// Clears the session cookies of the underlying client.
    pub fn reset_session(&self) {
        self.client.reset_session();
    }

    fn builder<R: Record>(&self) -> QueryBuilder<R> {
        QueryBuilder::new(Arc::clone(&self.client))
    }

    /// Dataset `m9d7-ebf2`.
    #[must_use]
    pub fn registered_vehicles(&self) -> QueryBuilder<RegisteredVehicle> {
        self.builder()
    }

    /// Dataset `8ys7-d773`.
    #[must_use]
    pub fn registered_vehicle_fuels(&self) -> QueryBuilder<RegisteredVehicleFuel> {
        self.builder()
    }

    /// Dataset `3huj-srit`.
    #[must_use]
    pub fn registered_vehicle_axles(&self) -> QueryBuilder<RegisteredVehicleAxle> {
        self.builder()
    }

    /// Dataset `vezc-m2t6`.
    #[must_use]
    pub fn registered_vehicle_bodyworks(&self) -> QueryBuilder<RegisteredVehicleBodywork> {
        self.builder()
    }

    /// Dataset `jhie-znh9`.
    #[must_use]
    pub fn registered_vehicle_bodywork_specifications(
        &self,
    ) -> QueryBuilder<RegisteredVehicleBodyworkSpecification> {
        self.builder()
    }

    /// Dataset `kmfi-hrps`.
    #[must_use]
    pub fn registered_vehicle_classes(&self) -> QueryBuilder<RegisteredVehicleClass> {
        self.builder()
    }

    /// Dataset `2ba7-embk`.
    #[must_use]
    pub fn registered_vehicle_subcategories(&self) -> QueryBuilder<RegisteredVehicleSubcategory> {
        self.builder()
    }

    /// Dataset `7ug8-2dtt`.
    #[must_use]
    pub fn registered_vehicle_special_features(
        &self,
    ) -> QueryBuilder<RegisteredVehicleSpecialFeature> {
        self.builder()
    }

    /// Dataset `3xwf-ince`.
    #[must_use]
    pub fn registered_vehicle_track_sets(&self) -> QueryBuilder<RegisteredVehicleTrackSet> {
        self.builder()
    }

    /// Dataset `jqs4-4kvw`.
    #[must_use]
    pub fn odometer_judgement_explanations(&self) -> QueryBuilder<OdometerJudgementExplanation> {
        self.builder()
    }

    /// Typed loaders that navigate between datasets.
    #[must_use]
    pub fn relations(&self) -> Relations<'_> {
        Relations::new(self)
    }

    /// Raw row fetch for a known dataset, as the Socrata API delivers it.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) when the request fails or RDW answers with a non-success status.
    pub async fn raw_rows<S: Into<SoqlParams>>(
        &self,
        dataset: DatasetId,
        query: S,
    ) -> Result<Vec<Row>> {
        self.client.get_rows(dataset.as_str(), &query.into()).await
    }

    /// Raw metadata document for a known dataset.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) when the request fails or RDW answers with a non-success status.
    pub async fn raw_metadata(&self, dataset: DatasetId) -> Result<Row> {
        self.client.get_metadata(dataset.as_str()).await
    }
}
