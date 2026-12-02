//! Typed record for RDW dataset `8ys7-d773`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/8ys7-d773.json` and re-run
//! `cargo xtask generate`.

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::RegisteredVehicleFuelField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor};

/// Typed record for RDW dataset `8ys7-d773`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisteredVehicleFuel {
    /// RDW field `kenteken`.
    pub license_plate: Option<String>,
    /// RDW field `brandstof_volgnummer`.
    pub sequence_number: Option<String>,
    /// RDW field `brandstof_omschrijving`.
    pub fuel_description: Option<String>,
    /// RDW field `brandstofverbruik_gecombineerd`.
    pub fuel_consumption_combined: Option<String>,
    /// RDW field `co2_uitstoot_gecombineerd`.
    pub co2_emissions_combined: Option<String>,
    /// RDW field `co2_uitstoot_gewogen`.
    pub co2_emissions_weighted: Option<String>,
    /// RDW field `geluidsniveau_rijdend`.
    pub noise_level_driving: Option<String>,
    /// RDW field `geluidsniveau_stationair`.
    pub noise_level_stationary: Option<String>,
    /// RDW field `emissiecode_omschrijving`.
    pub emission_class: Option<String>,
    /// RDW field `milieuklasse_eg_goedkeuring_licht`.
    pub environmental_class_light: Option<String>,
    /// RDW field `milieuklasse_eg_goedkeuring_zwaar`.
    pub environmental_class_heavy: Option<String>,
    /// RDW field `uitstoot_deeltjes_licht`.
    pub particulate_emissions_light: Option<String>,
    /// RDW field `uitstoot_deeltjes_zwaar`.
    pub particulate_emissions_heavy: Option<String>,
    /// RDW field `nettomaximumvermogen`.
    pub net_maximum_power: Option<String>,
    /// RDW field `nominaal_continu_maximumvermogen`.
    pub nominal_continuous_maximum_power: Option<String>,
    /// RDW field `toerental_geluidsniveau`.
    pub noise_level_rpm: Option<String>,
    /// RDW field `emis_deeltjes_type1_wltp`.
    pub wltp_particulate_emissions_type1: Option<String>,
    /// RDW field `emissie_co2_gecombineerd_wltp`.
    pub wltp_co2_emissions_combined: Option<String>,
    /// RDW field `emis_co2_gewogen_gecombineerd_wltp`.
    pub wltp_co2_emissions_weighted_combined: Option<String>,
    /// RDW field `brandstof_verbruik_gecombineerd_wltp`.
    pub wltp_fuel_consumption_combined: Option<String>,
    /// RDW field `brandstof_verbruik_gewogen_gecombineerd_wltp`.
    pub wltp_fuel_consumption_weighted_combined: Option<String>,
    /// RDW field `elektrisch_verbruik_enkel_elektrisch_wltp`.
    pub wltp_electric_consumption_electric_only: Option<String>,
    /// RDW field `actie_radius_enkel_elektrisch_wltp`.
    pub wltp_range_electric_only: Option<String>,
    /// RDW field `elektrisch_verbruik_extern_opladen_wltp`.
    pub wltp_electric_consumption_external_charging: Option<String>,
    /// RDW field `actie_radius_extern_opladen_wltp`.
    pub wltp_range_external_charging: Option<String>,
    /// RDW field `max_vermogen_15_minuten`.
    pub maximum_power15_minutes: Option<String>,
    /// RDW field `netto_max_vermogen_elektrisch`.
    pub net_maximum_power_electric: Option<String>,
    /// RDW field `klasse_hybride_elektrisch_voertuig`.
    pub hybrid_electric_vehicle_class: Option<String>,
    /// RDW field `opgegeven_maximum_snelheid`.
    pub declared_maximum_speed: Option<i64>,
    /// RDW field `uitlaatemissieniveau`.
    pub exhaust_emission_level: Option<String>,
    /// RDW field `co2_emissieklasse`.
    pub co2_emission_class: Option<String>,
    /// RDW field `brandstofverbruik_gewogen_gecombineerd`.
    pub fuel_consumption_weighted_combined: Option<String>,
    /// RDW field `elektriciteitsverbruik_gewogen_gecombineerd`.
    pub electricity_consumption_weighted_combined: Option<String>,
    /// RDW field `actieradius_extern_oplaadbaar`.
    pub range_external_chargeable: Option<String>,
    /// RDW field `actieradius`.
    pub range: Option<String>,
    /// RDW field `elektriciteitsverbruik_volledig_elektrisch`.
    pub electricity_consumption_fully_electric: Option<String>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicleFuels,
    record: "RegisteredVehicleFuel",
    fields: &[
        FieldDescriptor {
            rdw_key: "kenteken",
            variant: "LicensePlate",
            property: "license_plate",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "brandstof_volgnummer",
            variant: "SequenceNumber",
            property: "sequence_number",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "brandstof_omschrijving",
            variant: "FuelDescription",
            property: "fuel_description",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "brandstofverbruik_gecombineerd",
            variant: "FuelConsumptionCombined",
            property: "fuel_consumption_combined",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "co2_uitstoot_gecombineerd",
            variant: "Co2EmissionsCombined",
            property: "co2_emissions_combined",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "co2_uitstoot_gewogen",
            variant: "Co2EmissionsWeighted",
            property: "co2_emissions_weighted",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "geluidsniveau_rijdend",
            variant: "NoiseLevelDriving",
            property: "noise_level_driving",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "geluidsniveau_stationair",
            variant: "NoiseLevelStationary",
            property: "noise_level_stationary",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "emissiecode_omschrijving",
            variant: "EmissionClass",
            property: "emission_class",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "milieuklasse_eg_goedkeuring_licht",
            variant: "EnvironmentalClassLight",
            property: "environmental_class_light",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "milieuklasse_eg_goedkeuring_zwaar",
            variant: "EnvironmentalClassHeavy",
            property: "environmental_class_heavy",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "uitstoot_deeltjes_licht",
            variant: "ParticulateEmissionsLight",
            property: "particulate_emissions_light",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "uitstoot_deeltjes_zwaar",
            variant: "ParticulateEmissionsHeavy",
            property: "particulate_emissions_heavy",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "nettomaximumvermogen",
            variant: "NetMaximumPower",
            property: "net_maximum_power",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "nominaal_continu_maximumvermogen",
            variant: "NominalContinuousMaximumPower",
            property: "nominal_continuous_maximum_power",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "toerental_geluidsniveau",
            variant: "NoiseLevelRpm",
            property: "noise_level_rpm",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "emis_deeltjes_type1_wltp",
            variant: "WltpParticulateEmissionsType1",
            property: "wltp_particulate_emissions_type1",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "emissie_co2_gecombineerd_wltp",
            variant: "WltpCo2EmissionsCombined",
            property: "wltp_co2_emissions_combined",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "emis_co2_gewogen_gecombineerd_wltp",
            variant: "WltpCo2EmissionsWeightedCombined",
            property: "wltp_co2_emissions_weighted_combined",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "brandstof_verbruik_gecombineerd_wltp",
            variant: "WltpFuelConsumptionCombined",
            property: "wltp_fuel_consumption_combined",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "brandstof_verbruik_gewogen_gecombineerd_wltp",
            variant: "WltpFuelConsumptionWeightedCombined",
            property: "wltp_fuel_consumption_weighted_combined",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "elektrisch_verbruik_enkel_elektrisch_wltp",
            variant: "WltpElectricConsumptionElectricOnly",
            property: "wltp_electric_consumption_electric_only",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "actie_radius_enkel_elektrisch_wltp",
            variant: "WltpRangeElectricOnly",
            property: "wltp_range_electric_only",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "elektrisch_verbruik_extern_opladen_wltp",
            variant: "WltpElectricConsumptionExternalCharging",
            property: "wltp_electric_consumption_external_charging",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "actie_radius_extern_opladen_wltp",
            variant: "WltpRangeExternalCharging",
            property: "wltp_range_external_charging",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "max_vermogen_15_minuten",
            variant: "MaximumPower15Minutes",
            property: "maximum_power15_minutes",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "netto_max_vermogen_elektrisch",
            variant: "NetMaximumPowerElectric",
            property: "net_maximum_power_electric",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "klasse_hybride_elektrisch_voertuig",
            variant: "HybridElectricVehicleClass",
            property: "hybrid_electric_vehicle_class",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "opgegeven_maximum_snelheid",
            variant: "DeclaredMaximumSpeed",
            property: "declared_maximum_speed",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "uitlaatemissieniveau",
            variant: "ExhaustEmissionLevel",
            property: "exhaust_emission_level",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "co2_emissieklasse",
            variant: "Co2EmissionClass",
            property: "co2_emission_class",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "brandstofverbruik_gewogen_gecombineerd",
            variant: "FuelConsumptionWeightedCombined",
            property: "fuel_consumption_weighted_combined",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "elektriciteitsverbruik_gewogen_gecombineerd",
            variant: "ElectricityConsumptionWeightedCombined",
            property: "electricity_consumption_weighted_combined",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "actieradius_extern_oplaadbaar",
            variant: "RangeExternalChargeable",
            property: "range_external_chargeable",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "actieradius",
            variant: "Range",
            property: "range",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "elektriciteitsverbruik_volledig_elektrisch",
            variant: "ElectricityConsumptionFullyElectric",
            property: "electricity_consumption_fully_electric",
            cast: CastType::Decimal,
            vocabulary: None,
        },
    ],
};

impl Record for RegisteredVehicleFuel {
    type Field = RegisteredVehicleFuelField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    fn from_row(row: &Row) -> Self {
        Self {
            license_plate: cast::to_string(row.get("kenteken")),
            sequence_number: cast::to_string(row.get("brandstof_volgnummer")),
            fuel_description: cast::to_string(row.get("brandstof_omschrijving")),
            fuel_consumption_combined: cast::to_string(row.get("brandstofverbruik_gecombineerd")),
            co2_emissions_combined: cast::to_string(row.get("co2_uitstoot_gecombineerd")),
            co2_emissions_weighted: cast::to_string(row.get("co2_uitstoot_gewogen")),
            noise_level_driving: cast::to_string(row.get("geluidsniveau_rijdend")),
            noise_level_stationary: cast::to_string(row.get("geluidsniveau_stationair")),
            emission_class: cast::to_string(row.get("emissiecode_omschrijving")),
            environmental_class_light: cast::to_string(row.get("milieuklasse_eg_goedkeuring_licht")),
            environmental_class_heavy: cast::to_string(row.get("milieuklasse_eg_goedkeuring_zwaar")),
            particulate_emissions_light: cast::to_string(row.get("uitstoot_deeltjes_licht")),
            particulate_emissions_heavy: cast::to_string(row.get("uitstoot_deeltjes_zwaar")),
            net_maximum_power: cast::to_string(row.get("nettomaximumvermogen")),
            nominal_continuous_maximum_power: cast::to_string(row.get("nominaal_continu_maximumvermogen")),
            noise_level_rpm: cast::to_string(row.get("toerental_geluidsniveau")),
            wltp_particulate_emissions_type1: cast::to_string(row.get("emis_deeltjes_type1_wltp")),
            wltp_co2_emissions_combined: cast::to_string(row.get("emissie_co2_gecombineerd_wltp")),
            wltp_co2_emissions_weighted_combined: cast::to_string(row.get("emis_co2_gewogen_gecombineerd_wltp")),
            wltp_fuel_consumption_combined: cast::to_string(row.get("brandstof_verbruik_gecombineerd_wltp")),
            wltp_fuel_consumption_weighted_combined: cast::to_string(row.get("brandstof_verbruik_gewogen_gecombineerd_wltp")),
            wltp_electric_consumption_electric_only: cast::to_string(row.get("elektrisch_verbruik_enkel_elektrisch_wltp")),
            wltp_range_electric_only: cast::to_string(row.get("actie_radius_enkel_elektrisch_wltp")),
            wltp_electric_consumption_external_charging: cast::to_string(row.get("elektrisch_verbruik_extern_opladen_wltp")),
            wltp_range_external_charging: cast::to_string(row.get("actie_radius_extern_opladen_wltp")),
            maximum_power15_minutes: cast::to_string(row.get("max_vermogen_15_minuten")),
            net_maximum_power_electric: cast::to_string(row.get("netto_max_vermogen_elektrisch")),
            hybrid_electric_vehicle_class: cast::to_string(row.get("klasse_hybride_elektrisch_voertuig")),
            declared_maximum_speed: cast::to_integer(row.get("opgegeven_maximum_snelheid")),
            exhaust_emission_level: cast::to_string(row.get("uitlaatemissieniveau")),
            co2_emission_class: cast::to_string(row.get("co2_emissieklasse")),
            fuel_consumption_weighted_combined: cast::to_string(row.get("brandstofverbruik_gewogen_gecombineerd")),
            electricity_consumption_weighted_combined: cast::to_string(row.get("elektriciteitsverbruik_gewogen_gecombineerd")),
            range_external_chargeable: cast::to_string(row.get("actieradius_extern_oplaadbaar")),
            range: cast::to_string(row.get("actieradius")),
            electricity_consumption_fully_electric: cast::to_string(row.get("elektriciteitsverbruik_volledig_elektrisch")),
        }
    }
}
