//! Public-facing field names for RDW dataset `m9d7-ebf2`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/m9d7-ebf2.json` and re-run
//! `cargo xtask generate`.

use crate::data::Field;
use crate::schema::CastType;

/// Typed field names for RDW dataset `m9d7-ebf2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RegisteredVehicleField {
    /// RDW field `kenteken`.
    LicensePlate,
    /// RDW field `voertuigsoort`.
    VehicleType,
    /// RDW field `merk`.
    Brand,
    /// RDW field `handelsbenaming`.
    CommercialName,
    /// RDW field `bruto_bpm`.
    GrossBpm,
    /// RDW field `inrichting`.
    Configuration,
    /// RDW field `aantal_zitplaatsen`.
    SeatCount,
    /// RDW field `eerste_kleur`.
    PrimaryColor,
    /// RDW field `tweede_kleur`.
    SecondaryColor,
    /// RDW field `aantal_cilinders`.
    CylinderCount,
    /// RDW field `cilinderinhoud`.
    EngineDisplacement,
    /// RDW field `massa_ledig_voertuig`.
    EmptyMass,
    /// RDW field `toegestane_maximum_massa_voertuig`.
    PermittedMaximumMass,
    /// RDW field `massa_rijklaar`.
    ReadyToDriveMass,
    /// RDW field `maximum_massa_trekken_ongeremd`.
    MaximumUnbrakedTowingMass,
    /// RDW field `maximum_trekken_massa_geremd`.
    MaximumBrakedTowingMass,
    /// RDW field `wacht_op_keuren`.
    IsWaitingForInspection,
    /// RDW field `catalogusprijs`.
    CatalogPrice,
    /// RDW field `wam_verzekerd`.
    IsWamInsured,
    /// RDW field `maximale_constructiesnelheid`.
    MaximumDesignSpeed,
    /// RDW field `laadvermogen`.
    LoadCapacity,
    /// RDW field `oplegger_geremd`.
    SemiTrailerBrakedMass,
    /// RDW field `aanhangwagen_autonoom_geremd`.
    TrailerAutonomousBrakedMass,
    /// RDW field `aanhangwagen_middenas_geremd`.
    TrailerCenterAxleBrakedMass,
    /// RDW field `aantal_staanplaatsen`.
    StandingPlaceCount,
    /// RDW field `aantal_deuren`.
    DoorCount,
    /// RDW field `aantal_wielen`.
    WheelCount,
    /// RDW field `afstand_hart_koppeling_tot_achterzijde_voertuig`.
    DistanceCouplingToRear,
    /// RDW field `afstand_voorzijde_voertuig_tot_hart_koppeling`.
    DistanceFrontToCoupling,
    /// RDW field `afwijkende_maximum_snelheid`.
    AlternativeMaximumSpeed,
    /// RDW field `lengte`.
    Length,
    /// RDW field `breedte`.
    Width,
    /// RDW field `europese_voertuigcategorie`.
    EuropeanVehicleCategory,
    /// RDW field `europese_voertuigcategorie_toevoeging`.
    EuropeanVehicleCategoryAddition,
    /// RDW field `europese_uitvoeringcategorie_toevoeging`.
    EuropeanVariantCategoryAddition,
    /// RDW field `plaats_chassisnummer`.
    ChassisNumberLocation,
    /// RDW field `technische_max_massa_voertuig`.
    TechnicalMaximumMass,
    /// RDW field `type`.
    Type,
    /// RDW field `type_gasinstallatie`.
    GasInstallationType,
    /// RDW field `typegoedkeuringsnummer`.
    TypeApprovalNumber,
    /// RDW field `variant`.
    Variant,
    /// RDW field `uitvoering`.
    Execution,
    /// RDW field `volgnummer_wijziging_eu_typegoedkeuring`.
    EuTypeApprovalChangeSequenceNumber,
    /// RDW field `vermogen_massarijklaar`.
    PowerToReadyMassRatio,
    /// RDW field `wielbasis`.
    Wheelbase,
    /// RDW field `export_indicator`.
    IsExportRegistration,
    /// RDW field `openstaande_terugroepactie_indicator`.
    HasOpenRecall,
    /// RDW field `taxi_indicator`.
    IsTaxi,
    /// RDW field `maximum_massa_samenstelling`.
    MaximumCombinationMass,
    /// RDW field `aantal_rolstoelplaatsen`.
    WheelchairPlaceCount,
    /// RDW field `maximum_ondersteunende_snelheid`.
    MaximumAssistiveSpeed,
    /// RDW field `jaar_laatste_registratie_tellerstand`.
    LastOdometerRegistrationYear,
    /// RDW field `tellerstandoordeel`.
    OdometerJudgement,
    /// RDW field `code_toelichting_tellerstandoordeel`.
    OdometerJudgementCode,
    /// RDW field `tenaamstellen_mogelijk`.
    CanBeTransferred,
    /// RDW field `vervaldatum_apk_dt`.
    ApkExpiryDate,
    /// RDW field `datum_tenaamstelling_dt`.
    RegistrationDate,
    /// RDW field `datum_eerste_toelating_dt`.
    FirstAdmissionDate,
    /// RDW field `datum_eerste_tenaamstelling_in_nederland_dt`.
    FirstNetherlandsRegistrationDate,
    /// RDW field `vervaldatum_tachograaf_dt`.
    TachographExpiryDate,
    /// RDW field `maximum_last_onder_de_vooras_sen_tezamen_koppeling`.
    MaximumFrontAxleLoad,
    /// RDW field `type_remsysteem_voertuig_code`.
    BrakeSystemTypeCode,
    /// RDW field `rupsonderstelconfiguratiecode`.
    TrackChassisConfigurationCode,
    /// RDW field `wielbasis_voertuig_minimum`.
    WheelbaseMinimum,
    /// RDW field `wielbasis_voertuig_maximum`.
    WheelbaseMaximum,
    /// RDW field `lengte_voertuig_minimum`.
    LengthMinimum,
    /// RDW field `lengte_voertuig_maximum`.
    LengthMaximum,
    /// RDW field `breedte_voertuig_minimum`.
    WidthMinimum,
    /// RDW field `breedte_voertuig_maximum`.
    WidthMaximum,
    /// RDW field `hoogte_voertuig`.
    Height,
    /// RDW field `hoogte_voertuig_minimum`.
    HeightMinimum,
    /// RDW field `hoogte_voertuig_maximum`.
    HeightMaximum,
    /// RDW field `massa_bedrijfsklaar_minimaal`.
    OperationalMassMinimum,
    /// RDW field `massa_bedrijfsklaar_maximaal`.
    OperationalMassMaximum,
    /// RDW field `technisch_toelaatbaar_massa_koppelpunt`.
    TechnicalCouplingPointMass,
    /// RDW field `maximum_massa_technisch_maximaal`.
    TechnicalMaximumMassUpper,
    /// RDW field `maximum_massa_technisch_minimaal`.
    TechnicalMaximumMassLower,
    /// RDW field `subcategorie_nederland`.
    NetherlandsSubcategory,
    /// RDW field `verticale_belasting_koppelpunt_getrokken_voertuig`.
    CouplingPointVerticalLoadTrailer,
    /// RDW field `zuinigheidsclassificatie`.
    EfficiencyClassification,
    /// RDW field `registratie_datum_goedkeuring_afschrijvingsmoment_bpm_dt`.
    BpmDepreciationApprovalDate,
    /// RDW field `gem_lading_wrde`.
    AverageLoadValue,
    /// RDW field `aerodyn_voorz`.
    AerodynamicEquipment,
    /// RDW field `massa_alt_aandr`.
    AlternativeDriveAdditionalMass,
    /// RDW field `verl_cab_ind`.
    HasExtendedCab,
    /// RDW field `aantal_passagiers_zitplaatsen_wettelijk`.
    LegalPassengerSeatCount,
    /// RDW field `aanwijzingsnummer`.
    DesignationNumber,
}

impl RegisteredVehicleField {
    /// Every exposed field of the dataset, in schema order.
    pub const ALL: &'static [Self] = &[
        Self::LicensePlate,
        Self::VehicleType,
        Self::Brand,
        Self::CommercialName,
        Self::GrossBpm,
        Self::Configuration,
        Self::SeatCount,
        Self::PrimaryColor,
        Self::SecondaryColor,
        Self::CylinderCount,
        Self::EngineDisplacement,
        Self::EmptyMass,
        Self::PermittedMaximumMass,
        Self::ReadyToDriveMass,
        Self::MaximumUnbrakedTowingMass,
        Self::MaximumBrakedTowingMass,
        Self::IsWaitingForInspection,
        Self::CatalogPrice,
        Self::IsWamInsured,
        Self::MaximumDesignSpeed,
        Self::LoadCapacity,
        Self::SemiTrailerBrakedMass,
        Self::TrailerAutonomousBrakedMass,
        Self::TrailerCenterAxleBrakedMass,
        Self::StandingPlaceCount,
        Self::DoorCount,
        Self::WheelCount,
        Self::DistanceCouplingToRear,
        Self::DistanceFrontToCoupling,
        Self::AlternativeMaximumSpeed,
        Self::Length,
        Self::Width,
        Self::EuropeanVehicleCategory,
        Self::EuropeanVehicleCategoryAddition,
        Self::EuropeanVariantCategoryAddition,
        Self::ChassisNumberLocation,
        Self::TechnicalMaximumMass,
        Self::Type,
        Self::GasInstallationType,
        Self::TypeApprovalNumber,
        Self::Variant,
        Self::Execution,
        Self::EuTypeApprovalChangeSequenceNumber,
        Self::PowerToReadyMassRatio,
        Self::Wheelbase,
        Self::IsExportRegistration,
        Self::HasOpenRecall,
        Self::IsTaxi,
        Self::MaximumCombinationMass,
        Self::WheelchairPlaceCount,
        Self::MaximumAssistiveSpeed,
        Self::LastOdometerRegistrationYear,
        Self::OdometerJudgement,
        Self::OdometerJudgementCode,
        Self::CanBeTransferred,
        Self::ApkExpiryDate,
        Self::RegistrationDate,
        Self::FirstAdmissionDate,
        Self::FirstNetherlandsRegistrationDate,
        Self::TachographExpiryDate,
        Self::MaximumFrontAxleLoad,
        Self::BrakeSystemTypeCode,
        Self::TrackChassisConfigurationCode,
        Self::WheelbaseMinimum,
        Self::WheelbaseMaximum,
        Self::LengthMinimum,
        Self::LengthMaximum,
        Self::WidthMinimum,
        Self::WidthMaximum,
        Self::Height,
        Self::HeightMinimum,
        Self::HeightMaximum,
        Self::OperationalMassMinimum,
        Self::OperationalMassMaximum,
        Self::TechnicalCouplingPointMass,
        Self::TechnicalMaximumMassUpper,
        Self::TechnicalMaximumMassLower,
        Self::NetherlandsSubcategory,
        Self::CouplingPointVerticalLoadTrailer,
        Self::EfficiencyClassification,
        Self::BpmDepreciationApprovalDate,
        Self::AverageLoadValue,
        Self::AerodynamicEquipment,
        Self::AlternativeDriveAdditionalMass,
        Self::HasExtendedCab,
        Self::LegalPassengerSeatCount,
        Self::DesignationNumber,
    ];
}

impl Field for RegisteredVehicleField {
    fn rdw_key(self) -> &'static str {
        match self {
            Self::LicensePlate => "kenteken",
            Self::VehicleType => "voertuigsoort",
            Self::Brand => "merk",
            Self::CommercialName => "handelsbenaming",
            Self::GrossBpm => "bruto_bpm",
            Self::Configuration => "inrichting",
            Self::SeatCount => "aantal_zitplaatsen",
            Self::PrimaryColor => "eerste_kleur",
            Self::SecondaryColor => "tweede_kleur",
            Self::CylinderCount => "aantal_cilinders",
            Self::EngineDisplacement => "cilinderinhoud",
            Self::EmptyMass => "massa_ledig_voertuig",
            Self::PermittedMaximumMass => "toegestane_maximum_massa_voertuig",
            Self::ReadyToDriveMass => "massa_rijklaar",
            Self::MaximumUnbrakedTowingMass => "maximum_massa_trekken_ongeremd",
            Self::MaximumBrakedTowingMass => "maximum_trekken_massa_geremd",
            Self::IsWaitingForInspection => "wacht_op_keuren",
            Self::CatalogPrice => "catalogusprijs",
            Self::IsWamInsured => "wam_verzekerd",
            Self::MaximumDesignSpeed => "maximale_constructiesnelheid",
            Self::LoadCapacity => "laadvermogen",
            Self::SemiTrailerBrakedMass => "oplegger_geremd",
            Self::TrailerAutonomousBrakedMass => "aanhangwagen_autonoom_geremd",
            Self::TrailerCenterAxleBrakedMass => "aanhangwagen_middenas_geremd",
            Self::StandingPlaceCount => "aantal_staanplaatsen",
            Self::DoorCount => "aantal_deuren",
            Self::WheelCount => "aantal_wielen",
            Self::DistanceCouplingToRear => "afstand_hart_koppeling_tot_achterzijde_voertuig",
            Self::DistanceFrontToCoupling => "afstand_voorzijde_voertuig_tot_hart_koppeling",
            Self::AlternativeMaximumSpeed => "afwijkende_maximum_snelheid",
            Self::Length => "lengte",
            Self::Width => "breedte",
            Self::EuropeanVehicleCategory => "europese_voertuigcategorie",
            Self::EuropeanVehicleCategoryAddition => "europese_voertuigcategorie_toevoeging",
            Self::EuropeanVariantCategoryAddition => "europese_uitvoeringcategorie_toevoeging",
            Self::ChassisNumberLocation => "plaats_chassisnummer",
            Self::TechnicalMaximumMass => "technische_max_massa_voertuig",
            Self::Type => "type",
            Self::GasInstallationType => "type_gasinstallatie",
            Self::TypeApprovalNumber => "typegoedkeuringsnummer",
            Self::Variant => "variant",
            Self::Execution => "uitvoering",
            Self::EuTypeApprovalChangeSequenceNumber => "volgnummer_wijziging_eu_typegoedkeuring",
            Self::PowerToReadyMassRatio => "vermogen_massarijklaar",
            Self::Wheelbase => "wielbasis",
            Self::IsExportRegistration => "export_indicator",
            Self::HasOpenRecall => "openstaande_terugroepactie_indicator",
            Self::IsTaxi => "taxi_indicator",
            Self::MaximumCombinationMass => "maximum_massa_samenstelling",
            Self::WheelchairPlaceCount => "aantal_rolstoelplaatsen",
            Self::MaximumAssistiveSpeed => "maximum_ondersteunende_snelheid",
            Self::LastOdometerRegistrationYear => "jaar_laatste_registratie_tellerstand",
            Self::OdometerJudgement => "tellerstandoordeel",
            Self::OdometerJudgementCode => "code_toelichting_tellerstandoordeel",
            Self::CanBeTransferred => "tenaamstellen_mogelijk",
            Self::ApkExpiryDate => "vervaldatum_apk_dt",
            Self::RegistrationDate => "datum_tenaamstelling_dt",
            Self::FirstAdmissionDate => "datum_eerste_toelating_dt",
            Self::FirstNetherlandsRegistrationDate => "datum_eerste_tenaamstelling_in_nederland_dt",
            Self::TachographExpiryDate => "vervaldatum_tachograaf_dt",
            Self::MaximumFrontAxleLoad => "maximum_last_onder_de_vooras_sen_tezamen_koppeling",
            Self::BrakeSystemTypeCode => "type_remsysteem_voertuig_code",
            Self::TrackChassisConfigurationCode => "rupsonderstelconfiguratiecode",
            Self::WheelbaseMinimum => "wielbasis_voertuig_minimum",
            Self::WheelbaseMaximum => "wielbasis_voertuig_maximum",
            Self::LengthMinimum => "lengte_voertuig_minimum",
            Self::LengthMaximum => "lengte_voertuig_maximum",
            Self::WidthMinimum => "breedte_voertuig_minimum",
            Self::WidthMaximum => "breedte_voertuig_maximum",
            Self::Height => "hoogte_voertuig",
            Self::HeightMinimum => "hoogte_voertuig_minimum",
            Self::HeightMaximum => "hoogte_voertuig_maximum",
            Self::OperationalMassMinimum => "massa_bedrijfsklaar_minimaal",
            Self::OperationalMassMaximum => "massa_bedrijfsklaar_maximaal",
            Self::TechnicalCouplingPointMass => "technisch_toelaatbaar_massa_koppelpunt",
            Self::TechnicalMaximumMassUpper => "maximum_massa_technisch_maximaal",
            Self::TechnicalMaximumMassLower => "maximum_massa_technisch_minimaal",
            Self::NetherlandsSubcategory => "subcategorie_nederland",
            Self::CouplingPointVerticalLoadTrailer => "verticale_belasting_koppelpunt_getrokken_voertuig",
            Self::EfficiencyClassification => "zuinigheidsclassificatie",
            Self::BpmDepreciationApprovalDate => "registratie_datum_goedkeuring_afschrijvingsmoment_bpm_dt",
            Self::AverageLoadValue => "gem_lading_wrde",
            Self::AerodynamicEquipment => "aerodyn_voorz",
            Self::AlternativeDriveAdditionalMass => "massa_alt_aandr",
            Self::HasExtendedCab => "verl_cab_ind",
            Self::LegalPassengerSeatCount => "aantal_passagiers_zitplaatsen_wettelijk",
            Self::DesignationNumber => "aanwijzingsnummer",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::LicensePlate => "LicensePlate",
            Self::VehicleType => "VehicleType",
            Self::Brand => "Brand",
            Self::CommercialName => "CommercialName",
            Self::GrossBpm => "GrossBpm",
            Self::Configuration => "Configuration",
            Self::SeatCount => "SeatCount",
            Self::PrimaryColor => "PrimaryColor",
            Self::SecondaryColor => "SecondaryColor",
            Self::CylinderCount => "CylinderCount",
            Self::EngineDisplacement => "EngineDisplacement",
            Self::EmptyMass => "EmptyMass",
            Self::PermittedMaximumMass => "PermittedMaximumMass",
            Self::ReadyToDriveMass => "ReadyToDriveMass",
            Self::MaximumUnbrakedTowingMass => "MaximumUnbrakedTowingMass",
            Self::MaximumBrakedTowingMass => "MaximumBrakedTowingMass",
            Self::IsWaitingForInspection => "IsWaitingForInspection",
            Self::CatalogPrice => "CatalogPrice",
            Self::IsWamInsured => "IsWamInsured",
            Self::MaximumDesignSpeed => "MaximumDesignSpeed",
            Self::LoadCapacity => "LoadCapacity",
            Self::SemiTrailerBrakedMass => "SemiTrailerBrakedMass",
            Self::TrailerAutonomousBrakedMass => "TrailerAutonomousBrakedMass",
            Self::TrailerCenterAxleBrakedMass => "TrailerCenterAxleBrakedMass",
            Self::StandingPlaceCount => "StandingPlaceCount",
            Self::DoorCount => "DoorCount",
            Self::WheelCount => "WheelCount",
            Self::DistanceCouplingToRear => "DistanceCouplingToRear",
            Self::DistanceFrontToCoupling => "DistanceFrontToCoupling",
            Self::AlternativeMaximumSpeed => "AlternativeMaximumSpeed",
            Self::Length => "Length",
            Self::Width => "Width",
            Self::EuropeanVehicleCategory => "EuropeanVehicleCategory",
            Self::EuropeanVehicleCategoryAddition => "EuropeanVehicleCategoryAddition",
            Self::EuropeanVariantCategoryAddition => "EuropeanVariantCategoryAddition",
            Self::ChassisNumberLocation => "ChassisNumberLocation",
            Self::TechnicalMaximumMass => "TechnicalMaximumMass",
            Self::Type => "Type",
            Self::GasInstallationType => "GasInstallationType",
            Self::TypeApprovalNumber => "TypeApprovalNumber",
            Self::Variant => "Variant",
            Self::Execution => "Execution",
            Self::EuTypeApprovalChangeSequenceNumber => "EuTypeApprovalChangeSequenceNumber",
            Self::PowerToReadyMassRatio => "PowerToReadyMassRatio",
            Self::Wheelbase => "Wheelbase",
            Self::IsExportRegistration => "IsExportRegistration",
            Self::HasOpenRecall => "HasOpenRecall",
            Self::IsTaxi => "IsTaxi",
            Self::MaximumCombinationMass => "MaximumCombinationMass",
            Self::WheelchairPlaceCount => "WheelchairPlaceCount",
            Self::MaximumAssistiveSpeed => "MaximumAssistiveSpeed",
            Self::LastOdometerRegistrationYear => "LastOdometerRegistrationYear",
            Self::OdometerJudgement => "OdometerJudgement",
            Self::OdometerJudgementCode => "OdometerJudgementCode",
            Self::CanBeTransferred => "CanBeTransferred",
            Self::ApkExpiryDate => "ApkExpiryDate",
            Self::RegistrationDate => "RegistrationDate",
            Self::FirstAdmissionDate => "FirstAdmissionDate",
            Self::FirstNetherlandsRegistrationDate => "FirstNetherlandsRegistrationDate",
            Self::TachographExpiryDate => "TachographExpiryDate",
            Self::MaximumFrontAxleLoad => "MaximumFrontAxleLoad",
            Self::BrakeSystemTypeCode => "BrakeSystemTypeCode",
            Self::TrackChassisConfigurationCode => "TrackChassisConfigurationCode",
            Self::WheelbaseMinimum => "WheelbaseMinimum",
            Self::WheelbaseMaximum => "WheelbaseMaximum",
            Self::LengthMinimum => "LengthMinimum",
            Self::LengthMaximum => "LengthMaximum",
            Self::WidthMinimum => "WidthMinimum",
            Self::WidthMaximum => "WidthMaximum",
            Self::Height => "Height",
            Self::HeightMinimum => "HeightMinimum",
            Self::HeightMaximum => "HeightMaximum",
            Self::OperationalMassMinimum => "OperationalMassMinimum",
            Self::OperationalMassMaximum => "OperationalMassMaximum",
            Self::TechnicalCouplingPointMass => "TechnicalCouplingPointMass",
            Self::TechnicalMaximumMassUpper => "TechnicalMaximumMassUpper",
            Self::TechnicalMaximumMassLower => "TechnicalMaximumMassLower",
            Self::NetherlandsSubcategory => "NetherlandsSubcategory",
            Self::CouplingPointVerticalLoadTrailer => "CouplingPointVerticalLoadTrailer",
            Self::EfficiencyClassification => "EfficiencyClassification",
            Self::BpmDepreciationApprovalDate => "BpmDepreciationApprovalDate",
            Self::AverageLoadValue => "AverageLoadValue",
            Self::AerodynamicEquipment => "AerodynamicEquipment",
            Self::AlternativeDriveAdditionalMass => "AlternativeDriveAdditionalMass",
            Self::HasExtendedCab => "HasExtendedCab",
            Self::LegalPassengerSeatCount => "LegalPassengerSeatCount",
            Self::DesignationNumber => "DesignationNumber",
        }
    }

    fn cast_type(self) -> CastType {
        match self {
            Self::LicensePlate => CastType::String,
            Self::VehicleType => CastType::String,
            Self::Brand => CastType::String,
            Self::CommercialName => CastType::String,
            Self::GrossBpm => CastType::Decimal,
            Self::Configuration => CastType::String,
            Self::SeatCount => CastType::Integer,
            Self::PrimaryColor => CastType::String,
            Self::SecondaryColor => CastType::String,
            Self::CylinderCount => CastType::Integer,
            Self::EngineDisplacement => CastType::Integer,
            Self::EmptyMass => CastType::Integer,
            Self::PermittedMaximumMass => CastType::Integer,
            Self::ReadyToDriveMass => CastType::Integer,
            Self::MaximumUnbrakedTowingMass => CastType::Integer,
            Self::MaximumBrakedTowingMass => CastType::Integer,
            Self::IsWaitingForInspection => CastType::Boolean,
            Self::CatalogPrice => CastType::Decimal,
            Self::IsWamInsured => CastType::Boolean,
            Self::MaximumDesignSpeed => CastType::Integer,
            Self::LoadCapacity => CastType::Integer,
            Self::SemiTrailerBrakedMass => CastType::Integer,
            Self::TrailerAutonomousBrakedMass => CastType::Integer,
            Self::TrailerCenterAxleBrakedMass => CastType::Integer,
            Self::StandingPlaceCount => CastType::Integer,
            Self::DoorCount => CastType::Integer,
            Self::WheelCount => CastType::Integer,
            Self::DistanceCouplingToRear => CastType::Integer,
            Self::DistanceFrontToCoupling => CastType::Integer,
            Self::AlternativeMaximumSpeed => CastType::Integer,
            Self::Length => CastType::Integer,
            Self::Width => CastType::Integer,
            Self::EuropeanVehicleCategory => CastType::String,
            Self::EuropeanVehicleCategoryAddition => CastType::String,
            Self::EuropeanVariantCategoryAddition => CastType::String,
            Self::ChassisNumberLocation => CastType::String,
            Self::TechnicalMaximumMass => CastType::Integer,
            Self::Type => CastType::String,
            Self::GasInstallationType => CastType::String,
            Self::TypeApprovalNumber => CastType::String,
            Self::Variant => CastType::String,
            Self::Execution => CastType::String,
            Self::EuTypeApprovalChangeSequenceNumber => CastType::Integer,
            Self::PowerToReadyMassRatio => CastType::Decimal,
            Self::Wheelbase => CastType::Integer,
            Self::IsExportRegistration => CastType::Boolean,
            Self::HasOpenRecall => CastType::Boolean,
            Self::IsTaxi => CastType::Boolean,
            Self::MaximumCombinationMass => CastType::Integer,
            Self::WheelchairPlaceCount => CastType::Integer,
            Self::MaximumAssistiveSpeed => CastType::Integer,
            Self::LastOdometerRegistrationYear => CastType::Integer,
            Self::OdometerJudgement => CastType::String,
            Self::OdometerJudgementCode => CastType::String,
            Self::CanBeTransferred => CastType::Boolean,
            Self::ApkExpiryDate => CastType::CalendarDate,
            Self::RegistrationDate => CastType::CalendarDate,
            Self::FirstAdmissionDate => CastType::CalendarDate,
            Self::FirstNetherlandsRegistrationDate => CastType::CalendarDate,
            Self::TachographExpiryDate => CastType::CalendarDate,
            Self::MaximumFrontAxleLoad => CastType::Integer,
            Self::BrakeSystemTypeCode => CastType::String,
            Self::TrackChassisConfigurationCode => CastType::String,
            Self::WheelbaseMinimum => CastType::Integer,
            Self::WheelbaseMaximum => CastType::Integer,
            Self::LengthMinimum => CastType::Integer,
            Self::LengthMaximum => CastType::Integer,
            Self::WidthMinimum => CastType::Integer,
            Self::WidthMaximum => CastType::Integer,
            Self::Height => CastType::Integer,
            Self::HeightMinimum => CastType::Integer,
            Self::HeightMaximum => CastType::Integer,
            Self::OperationalMassMinimum => CastType::Integer,
            Self::OperationalMassMaximum => CastType::Integer,
            Self::TechnicalCouplingPointMass => CastType::Integer,
            Self::TechnicalMaximumMassUpper => CastType::Integer,
            Self::TechnicalMaximumMassLower => CastType::Integer,
            Self::NetherlandsSubcategory => CastType::String,
            Self::CouplingPointVerticalLoadTrailer => CastType::Integer,
            Self::EfficiencyClassification => CastType::String,
            Self::BpmDepreciationApprovalDate => CastType::CalendarDate,
            Self::AverageLoadValue => CastType::Decimal,
            Self::AerodynamicEquipment => CastType::String,
            Self::AlternativeDriveAdditionalMass => CastType::Integer,
            Self::HasExtendedCab => CastType::Boolean,
            Self::LegalPassengerSeatCount => CastType::Integer,
            Self::DesignationNumber => CastType::String,
        }
    }
}
