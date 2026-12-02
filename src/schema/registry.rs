use super::DatasetSchema;
use crate::data::Record;
use crate::datasets::DatasetId;
use crate::records::{
    OdometerJudgementExplanation, RegisteredVehicle, RegisteredVehicleAxle,
    RegisteredVehicleBodywork, RegisteredVehicleBodyworkSpecification, RegisteredVehicleClass,
    RegisteredVehicleFuel, RegisteredVehicleSpecialFeature, RegisteredVehicleSubcategory,
    RegisteredVehicleTrackSet,
};

/// Entry point for anything that needs to reason about dataset shapes at runtime.
///
/// ```
/// use rdw_opendata::DatasetId;
/// use rdw_opendata::schema::SchemaRegistry;
///
/// let schema = SchemaRegistry::new().get(DatasetId::RegisteredVehicles);
/// for field in schema.exposed_fields() {
///     println!("{} -> {} ({:?})", field.rdw_key, field.variant, field.cast);
/// }
/// assert!(schema.fields_with_vocabulary().count() > 0);
/// ```
#[derive(Debug, Clone, Default)]
pub struct SchemaRegistry;

impl SchemaRegistry {
    /// Creates the registry.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// The schema of one dataset.
    #[expect(
        clippy::unused_self,
        reason = "registry is an instance for API symmetry with DatasetRegistry"
    )]
    #[must_use]
    pub fn get(&self, id: DatasetId) -> &'static DatasetSchema {
        match id {
            DatasetId::RegisteredVehicles => RegisteredVehicle::schema(),
            DatasetId::RegisteredVehicleFuels => RegisteredVehicleFuel::schema(),
            DatasetId::RegisteredVehicleAxles => RegisteredVehicleAxle::schema(),
            DatasetId::RegisteredVehicleBodyworks => RegisteredVehicleBodywork::schema(),
            DatasetId::RegisteredVehicleBodyworkSpecifications => {
                RegisteredVehicleBodyworkSpecification::schema()
            }
            DatasetId::RegisteredVehicleClasses => RegisteredVehicleClass::schema(),
            DatasetId::RegisteredVehicleSubcategories => RegisteredVehicleSubcategory::schema(),
            DatasetId::RegisteredVehicleSpecialFeatures => {
                RegisteredVehicleSpecialFeature::schema()
            }
            DatasetId::RegisteredVehicleTrackSets => RegisteredVehicleTrackSet::schema(),
            DatasetId::OdometerJudgementExplanations => OdometerJudgementExplanation::schema(),
        }
    }

    /// Every dataset schema, in the order of [`DatasetId::ALL`].
    #[must_use]
    pub fn all() -> Vec<&'static DatasetSchema> {
        let registry = Self::new();
        DatasetId::ALL
            .into_iter()
            .map(|id| registry.get(id))
            .collect()
    }
}
