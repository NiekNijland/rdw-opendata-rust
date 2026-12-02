//! The in-scope RDW datasets and their public names.

use std::fmt;

use crate::error::{Error, Result};

/// Socrata ids of the supported RDW `Voertuigen` datasets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DatasetId {
    /// `m9d7-ebf2`, the registered vehicles.
    RegisteredVehicles,
    /// `8ys7-d773`, fuels and emissions per vehicle.
    RegisteredVehicleFuels,
    /// `3huj-srit`, axles per vehicle.
    RegisteredVehicleAxles,
    /// `vezc-m2t6`, bodyworks per vehicle.
    RegisteredVehicleBodyworks,
    /// `jhie-znh9`, bodywork specifications.
    RegisteredVehicleBodyworkSpecifications,
    /// `kmfi-hrps`, vehicle classes.
    RegisteredVehicleClasses,
    /// `2ba7-embk`, vehicle subcategories.
    RegisteredVehicleSubcategories,
    /// `7ug8-2dtt`, special features.
    RegisteredVehicleSpecialFeatures,
    /// `3xwf-ince`, track sets.
    RegisteredVehicleTrackSets,
    /// `jqs4-4kvw`, odometer judgement explanations.
    OdometerJudgementExplanations,
}

impl DatasetId {
    /// Every supported dataset.
    pub const ALL: [Self; 10] = [
        Self::RegisteredVehicles,
        Self::RegisteredVehicleFuels,
        Self::RegisteredVehicleAxles,
        Self::RegisteredVehicleBodyworks,
        Self::RegisteredVehicleBodyworkSpecifications,
        Self::RegisteredVehicleClasses,
        Self::RegisteredVehicleSubcategories,
        Self::RegisteredVehicleSpecialFeatures,
        Self::RegisteredVehicleTrackSets,
        Self::OdometerJudgementExplanations,
    ];

    /// The Socrata dataset id, for example `m9d7-ebf2`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RegisteredVehicles => "m9d7-ebf2",
            Self::RegisteredVehicleFuels => "8ys7-d773",
            Self::RegisteredVehicleAxles => "3huj-srit",
            Self::RegisteredVehicleBodyworks => "vezc-m2t6",
            Self::RegisteredVehicleBodyworkSpecifications => "jhie-znh9",
            Self::RegisteredVehicleClasses => "kmfi-hrps",
            Self::RegisteredVehicleSubcategories => "2ba7-embk",
            Self::RegisteredVehicleSpecialFeatures => "7ug8-2dtt",
            Self::RegisteredVehicleTrackSets => "3xwf-ince",
            Self::OdometerJudgementExplanations => "jqs4-4kvw",
        }
    }

    /// Looks a dataset up by its Socrata id.
    ///
    /// # Errors
    ///
    /// Returns [`Error::DatasetIdNotFound`] when no dataset has this id.
    pub fn from_id(id: &str) -> Result<Self> {
        Self::ALL
            .into_iter()
            .find(|dataset| dataset.as_str() == id)
            .ok_or_else(|| Error::DatasetIdNotFound(id.to_owned()))
    }

    /// The camelCase public name, for example `registeredVehicles`.
    #[must_use]
    pub const fn public_name(self) -> &'static str {
        match self {
            Self::RegisteredVehicles => "registeredVehicles",
            Self::RegisteredVehicleFuels => "registeredVehicleFuels",
            Self::RegisteredVehicleAxles => "registeredVehicleAxles",
            Self::RegisteredVehicleBodyworks => "registeredVehicleBodyworks",
            Self::RegisteredVehicleBodyworkSpecifications => {
                "registeredVehicleBodyworkSpecifications"
            }
            Self::RegisteredVehicleClasses => "registeredVehicleClasses",
            Self::RegisteredVehicleSubcategories => "registeredVehicleSubcategories",
            Self::RegisteredVehicleSpecialFeatures => "registeredVehicleSpecialFeatures",
            Self::RegisteredVehicleTrackSets => "registeredVehicleTrackSets",
            Self::OdometerJudgementExplanations => "odometerJudgementExplanations",
        }
    }
}

impl fmt::Display for DatasetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A registered dataset: its id and public name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatasetDefinition {
    /// Socrata dataset id.
    pub id: DatasetId,
    /// camelCase public name.
    pub public_name: &'static str,
}

/// Lookup of every in-scope dataset by id or public name.
#[derive(Debug, Clone, Default)]
pub struct DatasetRegistry;

impl DatasetRegistry {
    /// Creates the registry.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Every registered dataset.
    #[expect(
        clippy::unused_self,
        reason = "registry is an instance for API symmetry with SchemaRegistry"
    )]
    #[must_use]
    pub fn all(&self) -> Vec<DatasetDefinition> {
        DatasetId::ALL
            .into_iter()
            .map(|id| DatasetDefinition {
                id,
                public_name: id.public_name(),
            })
            .collect()
    }

    /// Looks a dataset up by id.
    #[expect(
        clippy::unused_self,
        reason = "registry is an instance for API symmetry with SchemaRegistry"
    )]
    #[must_use]
    pub fn get(&self, id: DatasetId) -> DatasetDefinition {
        DatasetDefinition {
            id,
            public_name: id.public_name(),
        }
    }

    /// Looks a dataset up by public name.
    ///
    /// # Errors
    ///
    /// Returns [`Error::DatasetNameNotFound`] when no dataset has this public name.
    pub fn get_by_name(&self, public_name: &str) -> Result<DatasetDefinition> {
        DatasetId::ALL
            .into_iter()
            .find(|id| id.public_name() == public_name)
            .map(|id| self.get(id))
            .ok_or_else(|| Error::DatasetNameNotFound(public_name.to_owned()))
    }
}
