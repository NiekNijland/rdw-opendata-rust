//! Public-facing field names for RDW dataset `8ys7-d773`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/8ys7-d773.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `8ys7-d773`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegisteredVehicleFuelField {
    /// RDW field `kenteken`.
    LicensePlate,
    /// RDW field `brandstof_volgnummer`.
    SequenceNumber,
    /// RDW field `brandstof_omschrijving`.
    FuelDescription,
    /// RDW field `brandstofverbruik_gecombineerd`.
    FuelConsumptionCombined,
    /// RDW field `co2_uitstoot_gecombineerd`.
    Co2EmissionsCombined,
    /// RDW field `co2_uitstoot_gewogen`.
    Co2EmissionsWeighted,
    /// RDW field `geluidsniveau_rijdend`.
    NoiseLevelDriving,
    /// RDW field `geluidsniveau_stationair`.
    NoiseLevelStationary,
    /// RDW field `emissiecode_omschrijving`.
    EmissionClass,
    /// RDW field `milieuklasse_eg_goedkeuring_licht`.
    EnvironmentalClassLight,
    /// RDW field `milieuklasse_eg_goedkeuring_zwaar`.
    EnvironmentalClassHeavy,
    /// RDW field `uitstoot_deeltjes_licht`.
    ParticulateEmissionsLight,
    /// RDW field `uitstoot_deeltjes_zwaar`.
    ParticulateEmissionsHeavy,
    /// RDW field `nettomaximumvermogen`.
    NetMaximumPower,
    /// RDW field `nominaal_continu_maximumvermogen`.
    NominalContinuousMaximumPower,
    /// RDW field `toerental_geluidsniveau`.
    NoiseLevelRpm,
    /// RDW field `emis_deeltjes_type1_wltp`.
    WltpParticulateEmissionsType1,
    /// RDW field `emissie_co2_gecombineerd_wltp`.
    WltpCo2EmissionsCombined,
    /// RDW field `emis_co2_gewogen_gecombineerd_wltp`.
    WltpCo2EmissionsWeightedCombined,
    /// RDW field `brandstof_verbruik_gecombineerd_wltp`.
    WltpFuelConsumptionCombined,
    /// RDW field `brandstof_verbruik_gewogen_gecombineerd_wltp`.
    WltpFuelConsumptionWeightedCombined,
    /// RDW field `elektrisch_verbruik_enkel_elektrisch_wltp`.
    WltpElectricConsumptionElectricOnly,
    /// RDW field `actie_radius_enkel_elektrisch_wltp`.
    WltpRangeElectricOnly,
    /// RDW field `elektrisch_verbruik_extern_opladen_wltp`.
    WltpElectricConsumptionExternalCharging,
    /// RDW field `actie_radius_extern_opladen_wltp`.
    WltpRangeExternalCharging,
    /// RDW field `max_vermogen_15_minuten`.
    MaximumPower15Minutes,
    /// RDW field `netto_max_vermogen_elektrisch`.
    NetMaximumPowerElectric,
    /// RDW field `klasse_hybride_elektrisch_voertuig`.
    HybridElectricVehicleClass,
    /// RDW field `opgegeven_maximum_snelheid`.
    DeclaredMaximumSpeed,
    /// RDW field `uitlaatemissieniveau`.
    ExhaustEmissionLevel,
    /// RDW field `co2_emissieklasse`.
    Co2EmissionClass,
    /// RDW field `brandstofverbruik_gewogen_gecombineerd`.
    FuelConsumptionWeightedCombined,
    /// RDW field `elektriciteitsverbruik_gewogen_gecombineerd`.
    ElectricityConsumptionWeightedCombined,
    /// RDW field `actieradius_extern_oplaadbaar`.
    RangeExternalChargeable,
    /// RDW field `actieradius`.
    Range,
    /// RDW field `elektriciteitsverbruik_volledig_elektrisch`.
    ElectricityConsumptionFullyElectric,
}

impl RegisteredVehicleFuelField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::LicensePlate,
        Self::SequenceNumber,
        Self::FuelDescription,
        Self::FuelConsumptionCombined,
        Self::Co2EmissionsCombined,
        Self::Co2EmissionsWeighted,
        Self::NoiseLevelDriving,
        Self::NoiseLevelStationary,
        Self::EmissionClass,
        Self::EnvironmentalClassLight,
        Self::EnvironmentalClassHeavy,
        Self::ParticulateEmissionsLight,
        Self::ParticulateEmissionsHeavy,
        Self::NetMaximumPower,
        Self::NominalContinuousMaximumPower,
        Self::NoiseLevelRpm,
        Self::WltpParticulateEmissionsType1,
        Self::WltpCo2EmissionsCombined,
        Self::WltpCo2EmissionsWeightedCombined,
        Self::WltpFuelConsumptionCombined,
        Self::WltpFuelConsumptionWeightedCombined,
        Self::WltpElectricConsumptionElectricOnly,
        Self::WltpRangeElectricOnly,
        Self::WltpElectricConsumptionExternalCharging,
        Self::WltpRangeExternalCharging,
        Self::MaximumPower15Minutes,
        Self::NetMaximumPowerElectric,
        Self::HybridElectricVehicleClass,
        Self::DeclaredMaximumSpeed,
        Self::ExhaustEmissionLevel,
        Self::Co2EmissionClass,
        Self::FuelConsumptionWeightedCombined,
        Self::ElectricityConsumptionWeightedCombined,
        Self::RangeExternalChargeable,
        Self::Range,
        Self::ElectricityConsumptionFullyElectric,
    ];
}

impl Field for RegisteredVehicleFuelField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::LicensePlate => "kenteken",
            Self::SequenceNumber => "brandstof_volgnummer",
            Self::FuelDescription => "brandstof_omschrijving",
            Self::FuelConsumptionCombined => "brandstofverbruik_gecombineerd",
            Self::Co2EmissionsCombined => "co2_uitstoot_gecombineerd",
            Self::Co2EmissionsWeighted => "co2_uitstoot_gewogen",
            Self::NoiseLevelDriving => "geluidsniveau_rijdend",
            Self::NoiseLevelStationary => "geluidsniveau_stationair",
            Self::EmissionClass => "emissiecode_omschrijving",
            Self::EnvironmentalClassLight => "milieuklasse_eg_goedkeuring_licht",
            Self::EnvironmentalClassHeavy => "milieuklasse_eg_goedkeuring_zwaar",
            Self::ParticulateEmissionsLight => "uitstoot_deeltjes_licht",
            Self::ParticulateEmissionsHeavy => "uitstoot_deeltjes_zwaar",
            Self::NetMaximumPower => "nettomaximumvermogen",
            Self::NominalContinuousMaximumPower => "nominaal_continu_maximumvermogen",
            Self::NoiseLevelRpm => "toerental_geluidsniveau",
            Self::WltpParticulateEmissionsType1 => "emis_deeltjes_type1_wltp",
            Self::WltpCo2EmissionsCombined => "emissie_co2_gecombineerd_wltp",
            Self::WltpCo2EmissionsWeightedCombined => "emis_co2_gewogen_gecombineerd_wltp",
            Self::WltpFuelConsumptionCombined => "brandstof_verbruik_gecombineerd_wltp",
            Self::WltpFuelConsumptionWeightedCombined => "brandstof_verbruik_gewogen_gecombineerd_wltp",
            Self::WltpElectricConsumptionElectricOnly => "elektrisch_verbruik_enkel_elektrisch_wltp",
            Self::WltpRangeElectricOnly => "actie_radius_enkel_elektrisch_wltp",
            Self::WltpElectricConsumptionExternalCharging => "elektrisch_verbruik_extern_opladen_wltp",
            Self::WltpRangeExternalCharging => "actie_radius_extern_opladen_wltp",
            Self::MaximumPower15Minutes => "max_vermogen_15_minuten",
            Self::NetMaximumPowerElectric => "netto_max_vermogen_elektrisch",
            Self::HybridElectricVehicleClass => "klasse_hybride_elektrisch_voertuig",
            Self::DeclaredMaximumSpeed => "opgegeven_maximum_snelheid",
            Self::ExhaustEmissionLevel => "uitlaatemissieniveau",
            Self::Co2EmissionClass => "co2_emissieklasse",
            Self::FuelConsumptionWeightedCombined => "brandstofverbruik_gewogen_gecombineerd",
            Self::ElectricityConsumptionWeightedCombined => "elektriciteitsverbruik_gewogen_gecombineerd",
            Self::RangeExternalChargeable => "actieradius_extern_oplaadbaar",
            Self::Range => "actieradius",
            Self::ElectricityConsumptionFullyElectric => "elektriciteitsverbruik_volledig_elektrisch",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::LicensePlate => "LicensePlate",
            Self::SequenceNumber => "SequenceNumber",
            Self::FuelDescription => "FuelDescription",
            Self::FuelConsumptionCombined => "FuelConsumptionCombined",
            Self::Co2EmissionsCombined => "Co2EmissionsCombined",
            Self::Co2EmissionsWeighted => "Co2EmissionsWeighted",
            Self::NoiseLevelDriving => "NoiseLevelDriving",
            Self::NoiseLevelStationary => "NoiseLevelStationary",
            Self::EmissionClass => "EmissionClass",
            Self::EnvironmentalClassLight => "EnvironmentalClassLight",
            Self::EnvironmentalClassHeavy => "EnvironmentalClassHeavy",
            Self::ParticulateEmissionsLight => "ParticulateEmissionsLight",
            Self::ParticulateEmissionsHeavy => "ParticulateEmissionsHeavy",
            Self::NetMaximumPower => "NetMaximumPower",
            Self::NominalContinuousMaximumPower => "NominalContinuousMaximumPower",
            Self::NoiseLevelRpm => "NoiseLevelRpm",
            Self::WltpParticulateEmissionsType1 => "WltpParticulateEmissionsType1",
            Self::WltpCo2EmissionsCombined => "WltpCo2EmissionsCombined",
            Self::WltpCo2EmissionsWeightedCombined => "WltpCo2EmissionsWeightedCombined",
            Self::WltpFuelConsumptionCombined => "WltpFuelConsumptionCombined",
            Self::WltpFuelConsumptionWeightedCombined => "WltpFuelConsumptionWeightedCombined",
            Self::WltpElectricConsumptionElectricOnly => "WltpElectricConsumptionElectricOnly",
            Self::WltpRangeElectricOnly => "WltpRangeElectricOnly",
            Self::WltpElectricConsumptionExternalCharging => "WltpElectricConsumptionExternalCharging",
            Self::WltpRangeExternalCharging => "WltpRangeExternalCharging",
            Self::MaximumPower15Minutes => "MaximumPower15Minutes",
            Self::NetMaximumPowerElectric => "NetMaximumPowerElectric",
            Self::HybridElectricVehicleClass => "HybridElectricVehicleClass",
            Self::DeclaredMaximumSpeed => "DeclaredMaximumSpeed",
            Self::ExhaustEmissionLevel => "ExhaustEmissionLevel",
            Self::Co2EmissionClass => "Co2EmissionClass",
            Self::FuelConsumptionWeightedCombined => "FuelConsumptionWeightedCombined",
            Self::ElectricityConsumptionWeightedCombined => "ElectricityConsumptionWeightedCombined",
            Self::RangeExternalChargeable => "RangeExternalChargeable",
            Self::Range => "Range",
            Self::ElectricityConsumptionFullyElectric => "ElectricityConsumptionFullyElectric",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::LicensePlate => CastType::String,
            Self::SequenceNumber => CastType::String,
            Self::FuelDescription => CastType::String,
            Self::FuelConsumptionCombined => CastType::Decimal,
            Self::Co2EmissionsCombined => CastType::Decimal,
            Self::Co2EmissionsWeighted => CastType::Decimal,
            Self::NoiseLevelDriving => CastType::Decimal,
            Self::NoiseLevelStationary => CastType::Decimal,
            Self::EmissionClass => CastType::String,
            Self::EnvironmentalClassLight => CastType::String,
            Self::EnvironmentalClassHeavy => CastType::String,
            Self::ParticulateEmissionsLight => CastType::Decimal,
            Self::ParticulateEmissionsHeavy => CastType::Decimal,
            Self::NetMaximumPower => CastType::Decimal,
            Self::NominalContinuousMaximumPower => CastType::Decimal,
            Self::NoiseLevelRpm => CastType::Decimal,
            Self::WltpParticulateEmissionsType1 => CastType::Decimal,
            Self::WltpCo2EmissionsCombined => CastType::Decimal,
            Self::WltpCo2EmissionsWeightedCombined => CastType::Decimal,
            Self::WltpFuelConsumptionCombined => CastType::Decimal,
            Self::WltpFuelConsumptionWeightedCombined => CastType::Decimal,
            Self::WltpElectricConsumptionElectricOnly => CastType::Decimal,
            Self::WltpRangeElectricOnly => CastType::Decimal,
            Self::WltpElectricConsumptionExternalCharging => CastType::Decimal,
            Self::WltpRangeExternalCharging => CastType::Decimal,
            Self::MaximumPower15Minutes => CastType::Decimal,
            Self::NetMaximumPowerElectric => CastType::Decimal,
            Self::HybridElectricVehicleClass => CastType::String,
            Self::DeclaredMaximumSpeed => CastType::Integer,
            Self::ExhaustEmissionLevel => CastType::String,
            Self::Co2EmissionClass => CastType::String,
            Self::FuelConsumptionWeightedCombined => CastType::Decimal,
            Self::ElectricityConsumptionWeightedCombined => CastType::Decimal,
            Self::RangeExternalChargeable => CastType::Decimal,
            Self::Range => CastType::Decimal,
            Self::ElectricityConsumptionFullyElectric => CastType::Decimal,
        }
    }
}
