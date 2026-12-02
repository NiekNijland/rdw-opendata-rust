//! Typed relation loaders between datasets.

use crate::error::{Error, Result};
use crate::fields::{
    OdometerJudgementExplanationField, RegisteredVehicleAxleField, RegisteredVehicleBodyworkField,
    RegisteredVehicleBodyworkSpecificationField, RegisteredVehicleClassField,
    RegisteredVehicleFuelField, RegisteredVehicleSpecialFeatureField,
    RegisteredVehicleSubcategoryField, RegisteredVehicleTrackSetField,
};
use crate::query::QueryBuilder;
use crate::rdw::Rdw;
use crate::records::{
    OdometerJudgementExplanation, RegisteredVehicle, RegisteredVehicleAxle,
    RegisteredVehicleBodywork, RegisteredVehicleBodyworkSpecification, RegisteredVehicleClass,
    RegisteredVehicleFuel, RegisteredVehicleSpecialFeature, RegisteredVehicleSubcategory,
    RegisteredVehicleTrackSet,
};

/// Typed relation loaders.
///
/// Each method takes the source record and returns a pre-filtered
/// [`QueryBuilder`] for the related dataset, so you can chain more filters
/// before fetching. Methods fail with [`Error::MissingRelationKey`] when a
/// join key is missing on the source, which prevents accidentally widening a
/// query to "everything where kenteken is null".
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
///     .await?
///     .expect("vehicle exists");
///
/// let fuels = rdw.relations().fuels_for(&vehicle)?.get().await?;
/// let bodyworks = rdw.relations().bodyworks_for(&vehicle)?.get().await?;
/// if let Some(bodywork) = bodyworks.first() {
///     let specifications = rdw.relations().specifications_for(bodywork)?.get().await?;
///     println!("{} fuels, {} specifications", fuels.len(), specifications.len());
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Relations<'a> {
    rdw: &'a Rdw,
}

fn require<'v>(value: Option<&'v String>, property: &'static str) -> Result<&'v str> {
    match value {
        Some(text) if !text.trim().is_empty() => Ok(text),
        _ => Err(Error::MissingRelationKey(property)),
    }
}

impl<'a> Relations<'a> {
    pub(crate) fn new(rdw: &'a Rdw) -> Self {
        Self { rdw }
    }

    /// Fuels of a vehicle.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingRelationKey`] when a join key is missing or blank on the source record.
    pub fn fuels_for(
        self,
        vehicle: &RegisteredVehicle,
    ) -> Result<QueryBuilder<RegisteredVehicleFuel>> {
        let plate = require(vehicle.license_plate.as_ref(), "license_plate")?;
        Ok(self
            .rdw
            .registered_vehicle_fuels()
            .where_eq(RegisteredVehicleFuelField::LicensePlate, plate))
    }

    /// Axles of a vehicle.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingRelationKey`] when a join key is missing or blank on the source record.
    pub fn axles_for(
        self,
        vehicle: &RegisteredVehicle,
    ) -> Result<QueryBuilder<RegisteredVehicleAxle>> {
        let plate = require(vehicle.license_plate.as_ref(), "license_plate")?;
        Ok(self
            .rdw
            .registered_vehicle_axles()
            .where_eq(RegisteredVehicleAxleField::LicensePlate, plate))
    }

    /// Bodyworks of a vehicle.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingRelationKey`] when a join key is missing or blank on the source record.
    pub fn bodyworks_for(
        self,
        vehicle: &RegisteredVehicle,
    ) -> Result<QueryBuilder<RegisteredVehicleBodywork>> {
        let plate = require(vehicle.license_plate.as_ref(), "license_plate")?;
        Ok(self
            .rdw
            .registered_vehicle_bodyworks()
            .where_eq(RegisteredVehicleBodyworkField::LicensePlate, plate))
    }

    /// Subcategories of a vehicle.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingRelationKey`] when a join key is missing or blank on the source record.
    pub fn subcategories_for(
        self,
        vehicle: &RegisteredVehicle,
    ) -> Result<QueryBuilder<RegisteredVehicleSubcategory>> {
        let plate = require(vehicle.license_plate.as_ref(), "license_plate")?;
        Ok(self
            .rdw
            .registered_vehicle_subcategories()
            .where_eq(RegisteredVehicleSubcategoryField::LicensePlate, plate))
    }

    /// Special features of a vehicle.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingRelationKey`] when a join key is missing or blank on the source record.
    pub fn special_features_for(
        self,
        vehicle: &RegisteredVehicle,
    ) -> Result<QueryBuilder<RegisteredVehicleSpecialFeature>> {
        let plate = require(vehicle.license_plate.as_ref(), "license_plate")?;
        Ok(self
            .rdw
            .registered_vehicle_special_features()
            .where_eq(RegisteredVehicleSpecialFeatureField::LicensePlate, plate))
    }

    /// Track sets of a vehicle.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingRelationKey`] when a join key is missing or blank on the source record.
    pub fn track_sets_for(
        self,
        vehicle: &RegisteredVehicle,
    ) -> Result<QueryBuilder<RegisteredVehicleTrackSet>> {
        let plate = require(vehicle.license_plate.as_ref(), "license_plate")?;
        Ok(self
            .rdw
            .registered_vehicle_track_sets()
            .where_eq(RegisteredVehicleTrackSetField::LicensePlate, plate))
    }

    /// The odometer judgement explanation of a vehicle.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingRelationKey`] when a join key is missing or blank on the source record.
    pub fn odometer_judgement_for(
        self,
        vehicle: &RegisteredVehicle,
    ) -> Result<QueryBuilder<OdometerJudgementExplanation>> {
        let code = require(
            vehicle.odometer_judgement_code.as_ref(),
            "odometer_judgement_code",
        )?;
        Ok(self.rdw.odometer_judgement_explanations().where_eq(
            OdometerJudgementExplanationField::OdometerJudgementCode,
            code,
        ))
    }

    /// Specifications of a bodywork, joined on license plate and sequence number.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingRelationKey`] when a join key is missing or blank on the source record.
    pub fn specifications_for(
        self,
        bodywork: &RegisteredVehicleBodywork,
    ) -> Result<QueryBuilder<RegisteredVehicleBodyworkSpecification>> {
        let plate = require(bodywork.license_plate.as_ref(), "license_plate")?;
        let sequence = require(bodywork.sequence_number.as_ref(), "sequence_number")?;
        Ok(self
            .rdw
            .registered_vehicle_bodywork_specifications()
            .where_eq(
                RegisteredVehicleBodyworkSpecificationField::LicensePlate,
                plate,
            )
            .where_eq(
                RegisteredVehicleBodyworkSpecificationField::SequenceNumber,
                sequence,
            ))
    }

    /// Vehicle classes of a bodywork, joined on license plate and sequence number.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingRelationKey`] when a join key is missing or blank on the source record.
    pub fn vehicle_classes_for(
        self,
        bodywork: &RegisteredVehicleBodywork,
    ) -> Result<QueryBuilder<RegisteredVehicleClass>> {
        let plate = require(bodywork.license_plate.as_ref(), "license_plate")?;
        let sequence = require(bodywork.sequence_number.as_ref(), "sequence_number")?;
        Ok(self
            .rdw
            .registered_vehicle_classes()
            .where_eq(RegisteredVehicleClassField::LicensePlate, plate)
            .where_eq(
                RegisteredVehicleClassField::BodyworkSequenceNumber,
                sequence,
            ))
    }
}
