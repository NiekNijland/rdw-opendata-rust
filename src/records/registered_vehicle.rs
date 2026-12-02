//! Typed record for RDW dataset `m9d7-ebf2`.
//!
//! GENERATED FILE, do not edit by hand. Update `schema/m9d7-ebf2.json` and re-run
//! `cargo xtask generate`.

use chrono::{DateTime, Utc};

use crate::data::{Record, Row, cast};
use crate::datasets::DatasetId;
use crate::fields::RegisteredVehicleField;
use crate::schema::{CastType, DatasetSchema, FieldDescriptor, ValueVocabulary};

/// Typed record for RDW dataset `m9d7-ebf2`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisteredVehicle {
    /// RDW field `kenteken`.
    pub license_plate: Option<String>,
    /// RDW field `voertuigsoort`.
    pub vehicle_type: Option<String>,
    /// RDW field `merk`.
    pub brand: Option<String>,
    /// RDW field `handelsbenaming`.
    pub commercial_name: Option<String>,
    /// RDW field `bruto_bpm`.
    pub gross_bpm: Option<String>,
    /// RDW field `inrichting`.
    pub configuration: Option<String>,
    /// RDW field `aantal_zitplaatsen`.
    pub seat_count: Option<i64>,
    /// RDW field `eerste_kleur`.
    pub primary_color: Option<String>,
    /// RDW field `tweede_kleur`.
    pub secondary_color: Option<String>,
    /// RDW field `aantal_cilinders`.
    pub cylinder_count: Option<i64>,
    /// RDW field `cilinderinhoud`.
    pub engine_displacement: Option<i64>,
    /// RDW field `massa_ledig_voertuig`.
    pub empty_mass: Option<i64>,
    /// RDW field `toegestane_maximum_massa_voertuig`.
    pub permitted_maximum_mass: Option<i64>,
    /// RDW field `massa_rijklaar`.
    pub ready_to_drive_mass: Option<i64>,
    /// RDW field `maximum_massa_trekken_ongeremd`.
    pub maximum_unbraked_towing_mass: Option<i64>,
    /// RDW field `maximum_trekken_massa_geremd`.
    pub maximum_braked_towing_mass: Option<i64>,
    /// RDW field `wacht_op_keuren`.
    pub is_waiting_for_inspection: Option<bool>,
    /// RDW field `catalogusprijs`.
    pub catalog_price: Option<String>,
    /// RDW field `wam_verzekerd`.
    pub is_wam_insured: Option<bool>,
    /// RDW field `maximale_constructiesnelheid`.
    pub maximum_design_speed: Option<i64>,
    /// RDW field `laadvermogen`.
    pub load_capacity: Option<i64>,
    /// RDW field `oplegger_geremd`.
    pub semi_trailer_braked_mass: Option<i64>,
    /// RDW field `aanhangwagen_autonoom_geremd`.
    pub trailer_autonomous_braked_mass: Option<i64>,
    /// RDW field `aanhangwagen_middenas_geremd`.
    pub trailer_center_axle_braked_mass: Option<i64>,
    /// RDW field `aantal_staanplaatsen`.
    pub standing_place_count: Option<i64>,
    /// RDW field `aantal_deuren`.
    pub door_count: Option<i64>,
    /// RDW field `aantal_wielen`.
    pub wheel_count: Option<i64>,
    /// RDW field `afstand_hart_koppeling_tot_achterzijde_voertuig`.
    pub distance_coupling_to_rear: Option<i64>,
    /// RDW field `afstand_voorzijde_voertuig_tot_hart_koppeling`.
    pub distance_front_to_coupling: Option<i64>,
    /// RDW field `afwijkende_maximum_snelheid`.
    pub alternative_maximum_speed: Option<i64>,
    /// RDW field `lengte`.
    pub length: Option<i64>,
    /// RDW field `breedte`.
    pub width: Option<i64>,
    /// RDW field `europese_voertuigcategorie`.
    pub european_vehicle_category: Option<String>,
    /// RDW field `europese_voertuigcategorie_toevoeging`.
    pub european_vehicle_category_addition: Option<String>,
    /// RDW field `europese_uitvoeringcategorie_toevoeging`.
    pub european_variant_category_addition: Option<String>,
    /// RDW field `plaats_chassisnummer`.
    pub chassis_number_location: Option<String>,
    /// RDW field `technische_max_massa_voertuig`.
    pub technical_maximum_mass: Option<i64>,
    /// RDW field `type`.
    pub r#type: Option<String>,
    /// RDW field `type_gasinstallatie`.
    pub gas_installation_type: Option<String>,
    /// RDW field `typegoedkeuringsnummer`.
    pub type_approval_number: Option<String>,
    /// RDW field `variant`.
    pub variant: Option<String>,
    /// RDW field `uitvoering`.
    pub execution: Option<String>,
    /// RDW field `volgnummer_wijziging_eu_typegoedkeuring`.
    pub eu_type_approval_change_sequence_number: Option<i64>,
    /// RDW field `vermogen_massarijklaar`.
    pub power_to_ready_mass_ratio: Option<String>,
    /// RDW field `wielbasis`.
    pub wheelbase: Option<i64>,
    /// RDW field `export_indicator`.
    pub is_export_registration: Option<bool>,
    /// RDW field `openstaande_terugroepactie_indicator`.
    pub has_open_recall: Option<bool>,
    /// RDW field `taxi_indicator`.
    pub is_taxi: Option<bool>,
    /// RDW field `maximum_massa_samenstelling`.
    pub maximum_combination_mass: Option<i64>,
    /// RDW field `aantal_rolstoelplaatsen`.
    pub wheelchair_place_count: Option<i64>,
    /// RDW field `maximum_ondersteunende_snelheid`.
    pub maximum_assistive_speed: Option<i64>,
    /// RDW field `jaar_laatste_registratie_tellerstand`.
    pub last_odometer_registration_year: Option<i64>,
    /// RDW field `tellerstandoordeel`.
    pub odometer_judgement: Option<String>,
    /// RDW field `code_toelichting_tellerstandoordeel`.
    pub odometer_judgement_code: Option<String>,
    /// RDW field `tenaamstellen_mogelijk`.
    pub can_be_transferred: Option<bool>,
    /// RDW field `vervaldatum_apk_dt`.
    pub apk_expiry_date: Option<DateTime<Utc>>,
    /// RDW field `datum_tenaamstelling_dt`.
    pub registration_date: Option<DateTime<Utc>>,
    /// RDW field `datum_eerste_toelating_dt`.
    pub first_admission_date: Option<DateTime<Utc>>,
    /// RDW field `datum_eerste_tenaamstelling_in_nederland_dt`.
    pub first_netherlands_registration_date: Option<DateTime<Utc>>,
    /// RDW field `vervaldatum_tachograaf_dt`.
    pub tachograph_expiry_date: Option<DateTime<Utc>>,
    /// RDW field `maximum_last_onder_de_vooras_sen_tezamen_koppeling`.
    pub maximum_front_axle_load: Option<i64>,
    /// RDW field `type_remsysteem_voertuig_code`.
    pub brake_system_type_code: Option<String>,
    /// RDW field `rupsonderstelconfiguratiecode`.
    pub track_chassis_configuration_code: Option<String>,
    /// RDW field `wielbasis_voertuig_minimum`.
    pub wheelbase_minimum: Option<i64>,
    /// RDW field `wielbasis_voertuig_maximum`.
    pub wheelbase_maximum: Option<i64>,
    /// RDW field `lengte_voertuig_minimum`.
    pub length_minimum: Option<i64>,
    /// RDW field `lengte_voertuig_maximum`.
    pub length_maximum: Option<i64>,
    /// RDW field `breedte_voertuig_minimum`.
    pub width_minimum: Option<i64>,
    /// RDW field `breedte_voertuig_maximum`.
    pub width_maximum: Option<i64>,
    /// RDW field `hoogte_voertuig`.
    pub height: Option<i64>,
    /// RDW field `hoogte_voertuig_minimum`.
    pub height_minimum: Option<i64>,
    /// RDW field `hoogte_voertuig_maximum`.
    pub height_maximum: Option<i64>,
    /// RDW field `massa_bedrijfsklaar_minimaal`.
    pub operational_mass_minimum: Option<i64>,
    /// RDW field `massa_bedrijfsklaar_maximaal`.
    pub operational_mass_maximum: Option<i64>,
    /// RDW field `technisch_toelaatbaar_massa_koppelpunt`.
    pub technical_coupling_point_mass: Option<i64>,
    /// RDW field `maximum_massa_technisch_maximaal`.
    pub technical_maximum_mass_upper: Option<i64>,
    /// RDW field `maximum_massa_technisch_minimaal`.
    pub technical_maximum_mass_lower: Option<i64>,
    /// RDW field `subcategorie_nederland`.
    pub netherlands_subcategory: Option<String>,
    /// RDW field `verticale_belasting_koppelpunt_getrokken_voertuig`.
    pub coupling_point_vertical_load_trailer: Option<i64>,
    /// RDW field `zuinigheidsclassificatie`.
    pub efficiency_classification: Option<String>,
    /// RDW field `registratie_datum_goedkeuring_afschrijvingsmoment_bpm_dt`.
    pub bpm_depreciation_approval_date: Option<DateTime<Utc>>,
    /// RDW field `gem_lading_wrde`.
    pub average_load_value: Option<String>,
    /// RDW field `aerodyn_voorz`.
    pub aerodynamic_equipment: Option<String>,
    /// RDW field `massa_alt_aandr`.
    pub alternative_drive_additional_mass: Option<i64>,
    /// RDW field `verl_cab_ind`.
    pub has_extended_cab: Option<bool>,
    /// RDW field `aantal_passagiers_zitplaatsen_wettelijk`.
    pub legal_passenger_seat_count: Option<i64>,
    /// RDW field `aanwijzingsnummer`.
    pub designation_number: Option<String>,
}

static SCHEMA: DatasetSchema = DatasetSchema {
    dataset_id: DatasetId::RegisteredVehicles,
    record: "RegisteredVehicle",
    fields: &[
        FieldDescriptor {
            rdw_key: "kenteken",
            variant: "LicensePlate",
            property: "license_plate",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "voertuigsoort",
            variant: "VehicleType",
            property: "vehicle_type",
            cast: CastType::String,
            vocabulary: Some(ValueVocabulary::closed(&[
                "Personenauto",
                "Bedrijfsauto",
                "Motorfiets",
                "Bromfiets",
                "Aanhangwagen",
            ])),
        },
        FieldDescriptor {
            rdw_key: "merk",
            variant: "Brand",
            property: "brand",
            cast: CastType::String,
            vocabulary: Some(ValueVocabulary::examples(&[
                "VOLKSWAGEN",
                "TOYOTA",
                "OPEL",
                "FORD",
                "RENAULT",
                "PEUGEOT",
                "BMW",
                "MERCEDES-BENZ",
                "AUDI",
                "KIA",
                "HYUNDAI",
                "FIAT",
                "VOLVO",
                "SKODA",
                "SEAT",
                "NISSAN",
                "CITROEN",
                "MAZDA",
                "HONDA",
                "MINI",
                "TESLA",
            ])),
        },
        FieldDescriptor {
            rdw_key: "handelsbenaming",
            variant: "CommercialName",
            property: "commercial_name",
            cast: CastType::String,
            vocabulary: Some(ValueVocabulary::examples(&[
                "POLO",
                "GOLF",
                "UP",
                "PASSAT",
                "TIGUAN",
                "AYGO",
                "YARIS",
                "COROLLA",
                "CORSA",
                "ASTRA",
                "CLIO",
                "MEGANE",
                "208",
                "308",
                "3",
                "5",
                "A1",
                "A3",
                "A4",
            ])),
        },
        FieldDescriptor {
            rdw_key: "vervaldatum_apk",
            variant: "ApkExpiryDateLegacy",
            property: "apk_expiry_date_legacy",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "datum_tenaamstelling",
            variant: "RegistrationDateLegacy",
            property: "registration_date_legacy",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "bruto_bpm",
            variant: "GrossBpm",
            property: "gross_bpm",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "inrichting",
            variant: "Configuration",
            property: "configuration",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aantal_zitplaatsen",
            variant: "SeatCount",
            property: "seat_count",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "eerste_kleur",
            variant: "PrimaryColor",
            property: "primary_color",
            cast: CastType::String,
            vocabulary: Some(ValueVocabulary::closed(&[
                "WIT",
                "ZWART",
                "GRIJS",
                "BLAUW",
                "ROOD",
                "GROEN",
                "GEEL",
                "BRUIN",
                "BEIGE",
                "PAARS",
                "ORANJE",
                "ZILVER",
                "GOUD",
                "ROZE",
            ])),
        },
        FieldDescriptor {
            rdw_key: "tweede_kleur",
            variant: "SecondaryColor",
            property: "secondary_color",
            cast: CastType::String,
            vocabulary: Some(ValueVocabulary::closed(&[
                "WIT",
                "ZWART",
                "GRIJS",
                "BLAUW",
                "ROOD",
                "GROEN",
                "GEEL",
                "BRUIN",
                "BEIGE",
                "PAARS",
                "ORANJE",
                "ZILVER",
                "GOUD",
                "ROZE",
            ])),
        },
        FieldDescriptor {
            rdw_key: "aantal_cilinders",
            variant: "CylinderCount",
            property: "cylinder_count",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "cilinderinhoud",
            variant: "EngineDisplacement",
            property: "engine_displacement",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "massa_ledig_voertuig",
            variant: "EmptyMass",
            property: "empty_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "toegestane_maximum_massa_voertuig",
            variant: "PermittedMaximumMass",
            property: "permitted_maximum_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "massa_rijklaar",
            variant: "ReadyToDriveMass",
            property: "ready_to_drive_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximum_massa_trekken_ongeremd",
            variant: "MaximumUnbrakedTowingMass",
            property: "maximum_unbraked_towing_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximum_trekken_massa_geremd",
            variant: "MaximumBrakedTowingMass",
            property: "maximum_braked_towing_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "datum_eerste_toelating",
            variant: "FirstAdmissionDateLegacy",
            property: "first_admission_date_legacy",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "datum_eerste_tenaamstelling_in_nederland",
            variant: "FirstNetherlandsRegistrationDateLegacy",
            property: "first_netherlands_registration_date_legacy",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "wacht_op_keuren",
            variant: "IsWaitingForInspection",
            property: "is_waiting_for_inspection",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "catalogusprijs",
            variant: "CatalogPrice",
            property: "catalog_price",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "wam_verzekerd",
            variant: "IsWamInsured",
            property: "is_wam_insured",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximale_constructiesnelheid",
            variant: "MaximumDesignSpeed",
            property: "maximum_design_speed",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "laadvermogen",
            variant: "LoadCapacity",
            property: "load_capacity",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "oplegger_geremd",
            variant: "SemiTrailerBrakedMass",
            property: "semi_trailer_braked_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aanhangwagen_autonoom_geremd",
            variant: "TrailerAutonomousBrakedMass",
            property: "trailer_autonomous_braked_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aanhangwagen_middenas_geremd",
            variant: "TrailerCenterAxleBrakedMass",
            property: "trailer_center_axle_braked_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aantal_staanplaatsen",
            variant: "StandingPlaceCount",
            property: "standing_place_count",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aantal_deuren",
            variant: "DoorCount",
            property: "door_count",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aantal_wielen",
            variant: "WheelCount",
            property: "wheel_count",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "afstand_hart_koppeling_tot_achterzijde_voertuig",
            variant: "DistanceCouplingToRear",
            property: "distance_coupling_to_rear",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "afstand_voorzijde_voertuig_tot_hart_koppeling",
            variant: "DistanceFrontToCoupling",
            property: "distance_front_to_coupling",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "afwijkende_maximum_snelheid",
            variant: "AlternativeMaximumSpeed",
            property: "alternative_maximum_speed",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "lengte",
            variant: "Length",
            property: "length",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "breedte",
            variant: "Width",
            property: "width",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "europese_voertuigcategorie",
            variant: "EuropeanVehicleCategory",
            property: "european_vehicle_category",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "europese_voertuigcategorie_toevoeging",
            variant: "EuropeanVehicleCategoryAddition",
            property: "european_vehicle_category_addition",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "europese_uitvoeringcategorie_toevoeging",
            variant: "EuropeanVariantCategoryAddition",
            property: "european_variant_category_addition",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "plaats_chassisnummer",
            variant: "ChassisNumberLocation",
            property: "chassis_number_location",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "technische_max_massa_voertuig",
            variant: "TechnicalMaximumMass",
            property: "technical_maximum_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "type",
            variant: "Type",
            property: "type",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "type_gasinstallatie",
            variant: "GasInstallationType",
            property: "gas_installation_type",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "typegoedkeuringsnummer",
            variant: "TypeApprovalNumber",
            property: "type_approval_number",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "variant",
            variant: "Variant",
            property: "variant",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "uitvoering",
            variant: "Execution",
            property: "execution",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "volgnummer_wijziging_eu_typegoedkeuring",
            variant: "EuTypeApprovalChangeSequenceNumber",
            property: "eu_type_approval_change_sequence_number",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "vermogen_massarijklaar",
            variant: "PowerToReadyMassRatio",
            property: "power_to_ready_mass_ratio",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "wielbasis",
            variant: "Wheelbase",
            property: "wheelbase",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "export_indicator",
            variant: "IsExportRegistration",
            property: "is_export_registration",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "openstaande_terugroepactie_indicator",
            variant: "HasOpenRecall",
            property: "has_open_recall",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "vervaldatum_tachograaf",
            variant: "TachographExpiryDateLegacy",
            property: "tachograph_expiry_date_legacy",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "taxi_indicator",
            variant: "IsTaxi",
            property: "is_taxi",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximum_massa_samenstelling",
            variant: "MaximumCombinationMass",
            property: "maximum_combination_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aantal_rolstoelplaatsen",
            variant: "WheelchairPlaceCount",
            property: "wheelchair_place_count",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximum_ondersteunende_snelheid",
            variant: "MaximumAssistiveSpeed",
            property: "maximum_assistive_speed",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "jaar_laatste_registratie_tellerstand",
            variant: "LastOdometerRegistrationYear",
            property: "last_odometer_registration_year",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "tellerstandoordeel",
            variant: "OdometerJudgement",
            property: "odometer_judgement",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "code_toelichting_tellerstandoordeel",
            variant: "OdometerJudgementCode",
            property: "odometer_judgement_code",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "tenaamstellen_mogelijk",
            variant: "CanBeTransferred",
            property: "can_be_transferred",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "vervaldatum_apk_dt",
            variant: "ApkExpiryDate",
            property: "apk_expiry_date",
            cast: CastType::CalendarDate,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "datum_tenaamstelling_dt",
            variant: "RegistrationDate",
            property: "registration_date",
            cast: CastType::CalendarDate,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "datum_eerste_toelating_dt",
            variant: "FirstAdmissionDate",
            property: "first_admission_date",
            cast: CastType::CalendarDate,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "datum_eerste_tenaamstelling_in_nederland_dt",
            variant: "FirstNetherlandsRegistrationDate",
            property: "first_netherlands_registration_date",
            cast: CastType::CalendarDate,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "vervaldatum_tachograaf_dt",
            variant: "TachographExpiryDate",
            property: "tachograph_expiry_date",
            cast: CastType::CalendarDate,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximum_last_onder_de_vooras_sen_tezamen_koppeling",
            variant: "MaximumFrontAxleLoad",
            property: "maximum_front_axle_load",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "type_remsysteem_voertuig_code",
            variant: "BrakeSystemTypeCode",
            property: "brake_system_type_code",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "rupsonderstelconfiguratiecode",
            variant: "TrackChassisConfigurationCode",
            property: "track_chassis_configuration_code",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "wielbasis_voertuig_minimum",
            variant: "WheelbaseMinimum",
            property: "wheelbase_minimum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "wielbasis_voertuig_maximum",
            variant: "WheelbaseMaximum",
            property: "wheelbase_maximum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "lengte_voertuig_minimum",
            variant: "LengthMinimum",
            property: "length_minimum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "lengte_voertuig_maximum",
            variant: "LengthMaximum",
            property: "length_maximum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "breedte_voertuig_minimum",
            variant: "WidthMinimum",
            property: "width_minimum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "breedte_voertuig_maximum",
            variant: "WidthMaximum",
            property: "width_maximum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "hoogte_voertuig",
            variant: "Height",
            property: "height",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "hoogte_voertuig_minimum",
            variant: "HeightMinimum",
            property: "height_minimum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "hoogte_voertuig_maximum",
            variant: "HeightMaximum",
            property: "height_maximum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "massa_bedrijfsklaar_minimaal",
            variant: "OperationalMassMinimum",
            property: "operational_mass_minimum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "massa_bedrijfsklaar_maximaal",
            variant: "OperationalMassMaximum",
            property: "operational_mass_maximum",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "technisch_toelaatbaar_massa_koppelpunt",
            variant: "TechnicalCouplingPointMass",
            property: "technical_coupling_point_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximum_massa_technisch_maximaal",
            variant: "TechnicalMaximumMassUpper",
            property: "technical_maximum_mass_upper",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "maximum_massa_technisch_minimaal",
            variant: "TechnicalMaximumMassLower",
            property: "technical_maximum_mass_lower",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "subcategorie_nederland",
            variant: "NetherlandsSubcategory",
            property: "netherlands_subcategory",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "verticale_belasting_koppelpunt_getrokken_voertuig",
            variant: "CouplingPointVerticalLoadTrailer",
            property: "coupling_point_vertical_load_trailer",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "zuinigheidsclassificatie",
            variant: "EfficiencyClassification",
            property: "efficiency_classification",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "registratie_datum_goedkeuring_afschrijvingsmoment_bpm",
            variant: "BpmDepreciationApprovalDateLegacy",
            property: "bpm_depreciation_approval_date_legacy",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "registratie_datum_goedkeuring_afschrijvingsmoment_bpm_dt",
            variant: "BpmDepreciationApprovalDate",
            property: "bpm_depreciation_approval_date",
            cast: CastType::CalendarDate,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "gem_lading_wrde",
            variant: "AverageLoadValue",
            property: "average_load_value",
            cast: CastType::Decimal,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aerodyn_voorz",
            variant: "AerodynamicEquipment",
            property: "aerodynamic_equipment",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "massa_alt_aandr",
            variant: "AlternativeDriveAdditionalMass",
            property: "alternative_drive_additional_mass",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "verl_cab_ind",
            variant: "HasExtendedCab",
            property: "has_extended_cab",
            cast: CastType::Boolean,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aantal_passagiers_zitplaatsen_wettelijk",
            variant: "LegalPassengerSeatCount",
            property: "legal_passenger_seat_count",
            cast: CastType::Integer,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "aanwijzingsnummer",
            variant: "DesignationNumber",
            property: "designation_number",
            cast: CastType::String,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "api_gekentekende_voertuigen_assen",
            variant: "AxlesApiUrl",
            property: "axles_api_url",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "api_gekentekende_voertuigen_brandstof",
            variant: "FuelsApiUrl",
            property: "fuels_api_url",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "api_gekentekende_voertuigen_carrosserie",
            variant: "BodyworksApiUrl",
            property: "bodyworks_api_url",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "api_gekentekende_voertuigen_carrosserie_specifiek",
            variant: "BodyworkSpecificationsApiUrl",
            property: "bodywork_specifications_api_url",
            cast: CastType::Excluded,
            vocabulary: None,
        },
        FieldDescriptor {
            rdw_key: "api_gekentekende_voertuigen_voertuigklasse",
            variant: "VehicleClassesApiUrl",
            property: "vehicle_classes_api_url",
            cast: CastType::Excluded,
            vocabulary: None,
        },
    ],
};

impl Record for RegisteredVehicle {
    type Field = RegisteredVehicleField;

    fn schema() -> &'static DatasetSchema {
        &SCHEMA
    }

    #[expect(clippy::too_many_lines, reason = "generated exhaustive table")]
    fn from_row(row: &Row) -> Self {
        Self {
            license_plate: cast::to_string(row.get("kenteken")),
            vehicle_type: cast::to_string(row.get("voertuigsoort")),
            brand: cast::to_string(row.get("merk")),
            commercial_name: cast::to_string(row.get("handelsbenaming")),
            gross_bpm: cast::to_string(row.get("bruto_bpm")),
            configuration: cast::to_string(row.get("inrichting")),
            seat_count: cast::to_integer(row.get("aantal_zitplaatsen")),
            primary_color: cast::to_string(row.get("eerste_kleur")),
            secondary_color: cast::to_string(row.get("tweede_kleur")),
            cylinder_count: cast::to_integer(row.get("aantal_cilinders")),
            engine_displacement: cast::to_integer(row.get("cilinderinhoud")),
            empty_mass: cast::to_integer(row.get("massa_ledig_voertuig")),
            permitted_maximum_mass: cast::to_integer(row.get("toegestane_maximum_massa_voertuig")),
            ready_to_drive_mass: cast::to_integer(row.get("massa_rijklaar")),
            maximum_unbraked_towing_mass: cast::to_integer(row.get("maximum_massa_trekken_ongeremd")),
            maximum_braked_towing_mass: cast::to_integer(row.get("maximum_trekken_massa_geremd")),
            is_waiting_for_inspection: cast::to_boolean(row.get("wacht_op_keuren")),
            catalog_price: cast::to_string(row.get("catalogusprijs")),
            is_wam_insured: cast::to_boolean(row.get("wam_verzekerd")),
            maximum_design_speed: cast::to_integer(row.get("maximale_constructiesnelheid")),
            load_capacity: cast::to_integer(row.get("laadvermogen")),
            semi_trailer_braked_mass: cast::to_integer(row.get("oplegger_geremd")),
            trailer_autonomous_braked_mass: cast::to_integer(row.get("aanhangwagen_autonoom_geremd")),
            trailer_center_axle_braked_mass: cast::to_integer(row.get("aanhangwagen_middenas_geremd")),
            standing_place_count: cast::to_integer(row.get("aantal_staanplaatsen")),
            door_count: cast::to_integer(row.get("aantal_deuren")),
            wheel_count: cast::to_integer(row.get("aantal_wielen")),
            distance_coupling_to_rear: cast::to_integer(row.get("afstand_hart_koppeling_tot_achterzijde_voertuig")),
            distance_front_to_coupling: cast::to_integer(row.get("afstand_voorzijde_voertuig_tot_hart_koppeling")),
            alternative_maximum_speed: cast::to_integer(row.get("afwijkende_maximum_snelheid")),
            length: cast::to_integer(row.get("lengte")),
            width: cast::to_integer(row.get("breedte")),
            european_vehicle_category: cast::to_string(row.get("europese_voertuigcategorie")),
            european_vehicle_category_addition: cast::to_string(row.get("europese_voertuigcategorie_toevoeging")),
            european_variant_category_addition: cast::to_string(row.get("europese_uitvoeringcategorie_toevoeging")),
            chassis_number_location: cast::to_string(row.get("plaats_chassisnummer")),
            technical_maximum_mass: cast::to_integer(row.get("technische_max_massa_voertuig")),
            r#type: cast::to_string(row.get("type")),
            gas_installation_type: cast::to_string(row.get("type_gasinstallatie")),
            type_approval_number: cast::to_string(row.get("typegoedkeuringsnummer")),
            variant: cast::to_string(row.get("variant")),
            execution: cast::to_string(row.get("uitvoering")),
            eu_type_approval_change_sequence_number: cast::to_integer(row.get("volgnummer_wijziging_eu_typegoedkeuring")),
            power_to_ready_mass_ratio: cast::to_string(row.get("vermogen_massarijklaar")),
            wheelbase: cast::to_integer(row.get("wielbasis")),
            is_export_registration: cast::to_boolean(row.get("export_indicator")),
            has_open_recall: cast::to_boolean(row.get("openstaande_terugroepactie_indicator")),
            is_taxi: cast::to_boolean(row.get("taxi_indicator")),
            maximum_combination_mass: cast::to_integer(row.get("maximum_massa_samenstelling")),
            wheelchair_place_count: cast::to_integer(row.get("aantal_rolstoelplaatsen")),
            maximum_assistive_speed: cast::to_integer(row.get("maximum_ondersteunende_snelheid")),
            last_odometer_registration_year: cast::to_integer(row.get("jaar_laatste_registratie_tellerstand")),
            odometer_judgement: cast::to_string(row.get("tellerstandoordeel")),
            odometer_judgement_code: cast::to_string(row.get("code_toelichting_tellerstandoordeel")),
            can_be_transferred: cast::to_boolean(row.get("tenaamstellen_mogelijk")),
            apk_expiry_date: cast::to_calendar_date(row.get("vervaldatum_apk_dt")),
            registration_date: cast::to_calendar_date(row.get("datum_tenaamstelling_dt")),
            first_admission_date: cast::to_calendar_date(row.get("datum_eerste_toelating_dt")),
            first_netherlands_registration_date: cast::to_calendar_date(row.get("datum_eerste_tenaamstelling_in_nederland_dt")),
            tachograph_expiry_date: cast::to_calendar_date(row.get("vervaldatum_tachograaf_dt")),
            maximum_front_axle_load: cast::to_integer(row.get("maximum_last_onder_de_vooras_sen_tezamen_koppeling")),
            brake_system_type_code: cast::to_string(row.get("type_remsysteem_voertuig_code")),
            track_chassis_configuration_code: cast::to_string(row.get("rupsonderstelconfiguratiecode")),
            wheelbase_minimum: cast::to_integer(row.get("wielbasis_voertuig_minimum")),
            wheelbase_maximum: cast::to_integer(row.get("wielbasis_voertuig_maximum")),
            length_minimum: cast::to_integer(row.get("lengte_voertuig_minimum")),
            length_maximum: cast::to_integer(row.get("lengte_voertuig_maximum")),
            width_minimum: cast::to_integer(row.get("breedte_voertuig_minimum")),
            width_maximum: cast::to_integer(row.get("breedte_voertuig_maximum")),
            height: cast::to_integer(row.get("hoogte_voertuig")),
            height_minimum: cast::to_integer(row.get("hoogte_voertuig_minimum")),
            height_maximum: cast::to_integer(row.get("hoogte_voertuig_maximum")),
            operational_mass_minimum: cast::to_integer(row.get("massa_bedrijfsklaar_minimaal")),
            operational_mass_maximum: cast::to_integer(row.get("massa_bedrijfsklaar_maximaal")),
            technical_coupling_point_mass: cast::to_integer(row.get("technisch_toelaatbaar_massa_koppelpunt")),
            technical_maximum_mass_upper: cast::to_integer(row.get("maximum_massa_technisch_maximaal")),
            technical_maximum_mass_lower: cast::to_integer(row.get("maximum_massa_technisch_minimaal")),
            netherlands_subcategory: cast::to_string(row.get("subcategorie_nederland")),
            coupling_point_vertical_load_trailer: cast::to_integer(row.get("verticale_belasting_koppelpunt_getrokken_voertuig")),
            efficiency_classification: cast::to_string(row.get("zuinigheidsclassificatie")),
            bpm_depreciation_approval_date: cast::to_calendar_date(row.get("registratie_datum_goedkeuring_afschrijvingsmoment_bpm_dt")),
            average_load_value: cast::to_string(row.get("gem_lading_wrde")),
            aerodynamic_equipment: cast::to_string(row.get("aerodyn_voorz")),
            alternative_drive_additional_mass: cast::to_integer(row.get("massa_alt_aandr")),
            has_extended_cab: cast::to_boolean(row.get("verl_cab_ind")),
            legal_passenger_seat_count: cast::to_integer(row.get("aantal_passagiers_zitplaatsen_wettelijk")),
            designation_number: cast::to_string(row.get("aanwijzingsnummer")),
        }
    }
}
