//! Port of `HydratorTest` and `ValueCasterTest`.
#![cfg(test)]

pub mod common;

use chrono::{TimeZone, Utc};
use common::fixture_json;
use rdw_opendata::data::cast::{self, FieldValue};
use rdw_opendata::records::RegisteredVehicle;
use rdw_opendata::schema::CastType;
use rdw_opendata::{Record, Row};
use serde_json::{Value, json};

#[test]
fn hydrates_a_registered_vehicle_with_mixed_types() {
    let Value::Object(row) = fixture_json("vehicle_row.json") else {
        panic!("fixture is an object");
    };

    let vehicle = RegisteredVehicle::from_row(&row);

    assert_eq!(vehicle.license_plate.as_deref(), Some("6ZNS30"));
    assert_eq!(vehicle.brand.as_deref(), Some("VOLKSWAGEN"));
    assert_eq!(vehicle.commercial_name.as_deref(), Some("POLO"));
    assert_eq!(vehicle.seat_count, Some(5));
    assert_eq!(vehicle.empty_mass, Some(1050));
    assert_eq!(vehicle.catalog_price.as_deref(), Some("16890.50"));
    assert_eq!(vehicle.is_wam_insured, Some(true));
    assert_eq!(vehicle.can_be_transferred, Some(true));
    assert_eq!(vehicle.has_open_recall, Some(false));
    assert_eq!(
        vehicle.registration_date,
        Some(Utc.with_ymd_and_hms(2022, 9, 30, 0, 0, 0).unwrap())
    );
    assert_eq!(
        vehicle.registration_date.unwrap().to_rfc3339(),
        "2022-09-30T00:00:00+00:00"
    );
    assert_eq!(
        vehicle.apk_expiry_date,
        Some(Utc.with_ymd_and_hms(2026, 11, 3, 0, 0, 0).unwrap())
    );
    assert_eq!(vehicle.vehicle_type, None);
    assert_eq!(vehicle.primary_color, None);
}

fn row(value: &Value) -> Row {
    value.as_object().cloned().unwrap()
}

#[test]
fn missing_and_empty_values_hydrate_to_none() {
    let vehicle =
        RegisteredVehicle::from_row(&row(&json!({"merk": "", "aantal_zitplaatsen": null})));

    assert_eq!(vehicle, RegisteredVehicle::default());
}

#[test]
fn null_and_empty_string_become_null_for_any_type() {
    for cast_type in CastType::ALL {
        assert_eq!(
            cast::cast(cast_type, None),
            FieldValue::Null,
            "none for {cast_type:?}"
        );
        assert_eq!(
            cast::cast(cast_type, Some(&Value::Null)),
            FieldValue::Null,
            "null for {cast_type:?}"
        );
        assert_eq!(
            cast::cast(cast_type, Some(&json!(""))),
            FieldValue::Null,
            "empty for {cast_type:?}"
        );
    }
}

#[test]
fn string_cast() {
    assert_eq!(
        cast::cast(CastType::String, Some(&json!("hello"))),
        FieldValue::String("hello".to_owned())
    );
    assert_eq!(
        cast::cast(CastType::String, Some(&json!(42))),
        FieldValue::String("42".to_owned())
    );
}

#[test]
fn integer_cast() {
    assert_eq!(
        cast::cast(CastType::Integer, Some(&json!("1050"))),
        FieldValue::Integer(1050)
    );
    assert_eq!(
        cast::cast(CastType::Integer, Some(&json!("0"))),
        FieldValue::Integer(0)
    );
    assert_eq!(
        cast::cast(CastType::Integer, Some(&json!(7))),
        FieldValue::Integer(7)
    );
    assert_eq!(
        cast::cast(CastType::Integer, Some(&json!("12.9"))),
        FieldValue::Integer(12)
    );
    assert_eq!(
        cast::cast(CastType::Integer, Some(&json!("not-a-number"))),
        FieldValue::Null
    );
}

#[test]
fn decimal_cast_keeps_string() {
    assert_eq!(
        cast::cast(CastType::Decimal, Some(&json!("16890.50"))),
        FieldValue::String("16890.50".to_owned())
    );
    assert_eq!(
        cast::cast(CastType::Decimal, Some(&json!("0.00000000000001"))),
        FieldValue::String("0.00000000000001".to_owned())
    );
}

#[test]
fn boolean_cast() {
    let cases = [
        ("Ja", Some(true)),
        ("ja", Some(true)),
        ("Nee", Some(false)),
        ("nee", Some(false)),
        ("Misschien", None),
        ("1", None),
    ];
    for (input, expected) in cases {
        let expected = expected.map_or(FieldValue::Null, FieldValue::Boolean);
        assert_eq!(
            cast::cast(CastType::Boolean, Some(&json!(input))),
            expected,
            "{input}"
        );
    }
}

fn midnight(year: i32, month: u32, day: u32) -> FieldValue {
    FieldValue::Date(Utc.with_ymd_and_hms(year, month, day, 0, 0, 0).unwrap())
}

#[test]
fn calendar_date_parses_iso_payload_to_midnight_utc() {
    let date = cast::cast(
        CastType::CalendarDate,
        Some(&json!("2024-05-16T00:00:00.000")),
    );

    assert_eq!(date, midnight(2024, 5, 16));
    let FieldValue::Date(date) = date else {
        panic!("expected a date, got {date:?}");
    };
    assert_eq!(date.to_rfc3339(), "2024-05-16T00:00:00+00:00");
}

#[test]
fn calendar_date_accepts_plain_y_m_d_input() {
    assert_eq!(
        cast::cast(CastType::CalendarDate, Some(&json!("2024-05-16"))),
        midnight(2024, 5, 16)
    );
}

#[test]
fn calendar_date_rejects_garbage() {
    assert_eq!(
        cast::cast(CastType::CalendarDate, Some(&json!("not-a-date"))),
        FieldValue::Null
    );
    assert_eq!(
        cast::cast(CastType::CalendarDate, Some(&json!("abc"))),
        FieldValue::Null
    );
    assert_eq!(
        cast::cast(CastType::CalendarDate, Some(&json!("20240516xx"))),
        FieldValue::Null
    );
}

#[test]
fn calendar_date_rejects_overflowing_dates() {
    assert_eq!(
        cast::cast(CastType::CalendarDate, Some(&json!("2024-02-30"))),
        FieldValue::Null
    );
    assert_eq!(
        cast::cast(CastType::CalendarDate, Some(&json!("2024-13-01"))),
        FieldValue::Null
    );
}

#[test]
fn numeric_date_parses_ymd() {
    assert_eq!(
        cast::cast(CastType::NumericDate, Some(&json!("20240516"))),
        midnight(2024, 5, 16)
    );
}

#[test]
fn numeric_date_rejects_non_eight_digit_strings() {
    for input in ["20240516T", "202405", "YYYYMMDD"] {
        assert_eq!(
            cast::cast(CastType::NumericDate, Some(&json!(input))),
            FieldValue::Null,
            "{input}"
        );
    }
}

#[test]
fn numeric_date_rejects_overflowing_dates() {
    assert_eq!(
        cast::cast(CastType::NumericDate, Some(&json!("20240230"))),
        FieldValue::Null
    );
    assert_eq!(
        cast::cast(CastType::NumericDate, Some(&json!("20241301"))),
        FieldValue::Null
    );
}

#[test]
fn excluded_always_returns_null() {
    assert_eq!(
        cast::cast(CastType::Excluded, Some(&json!("anything"))),
        FieldValue::Null
    );
}
