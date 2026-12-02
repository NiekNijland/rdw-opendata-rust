//! Port of `QueryBuilderTest`.
//!
//! Cases that the Rust type system rules out (a field enum from another
//! dataset, a `null` comparison value, a callback that returns nothing, an
//! unknown operator as an enum) are covered by the compile-fail examples in
//! `docs/query-builder.md` and by the `Operator` parsing tests below.
#![cfg(test)]

pub mod common;

use chrono::{DateTime, TimeZone, Utc};
use common::{builder, fixture, json_response, params};
use rdw_opendata::fields::{RegisteredVehicleField as F, RegisteredVehicleFuelField};
use rdw_opendata::records::RegisteredVehicle;
use rdw_opendata::{Error, FieldValue, HttpResponse, Operator, QueryBuilder, SortDirection};
use serde_json::json;

fn empty() -> QueryBuilder<RegisteredVehicle> {
    builder(vec![]).0
}

fn invalid_message(builder: &QueryBuilder<RegisteredVehicle>) -> String {
    match builder.to_soql_params() {
        Err(Error::InvalidQuery(message)) => message,
        other => panic!("expected InvalidQuery, got {other:?}"),
    }
}

#[test]
fn typed_where_translates_to_rdw_field_keys() {
    let query = empty()
        .where_eq(F::CommercialName, "GSX-R 1100")
        .where_eq(F::CanBeTransferred, true);

    assert_eq!(
        params(&query).get("$where"),
        Some("(handelsbenaming = 'GSX-R 1100') AND (tenaamstellen_mogelijk = 'Ja')")
    );
}

#[test]
fn bool_to_ja_nee_only_kicks_in_for_boolean_typed_fields() {
    let query = empty().where_eq(F::SeatCount, true);

    assert_eq!(
        params(&query).get("$where"),
        Some("aantal_zitplaatsen = true")
    );
}

#[test]
fn bool_false_on_a_boolean_field_becomes_nee() {
    let query = empty().where_eq(F::HasOpenRecall, false);

    assert_eq!(
        params(&query).get("$where"),
        Some("openstaande_terugroepactie_indicator = 'Nee'")
    );
}

#[test]
fn string_values_escape_single_quotes() {
    let query = empty().where_eq(F::CommercialName, "L'EXCEPTION");

    assert_eq!(
        params(&query).get("$where"),
        Some("handelsbenaming = 'L''EXCEPTION'")
    );
}

#[test]
fn datetime_values_are_iso8601_with_milliseconds() {
    let date = Utc.with_ymd_and_hms(1991, 6, 15, 0, 0, 0).unwrap();
    let query = empty().where_op(F::FirstAdmissionDate, Operator::GreaterThanOrEqual, date);

    assert_eq!(
        params(&query).get("$where"),
        Some("datum_eerste_toelating_dt >= '1991-06-15T00:00:00.000'")
    );
}

#[test]
fn datetime_values_are_normalized_to_utc_before_serialization() {
    let date = DateTime::parse_from_rfc3339("2024-07-01T12:00:00+02:00").unwrap();
    let query = empty().where_op(F::FirstAdmissionDate, Operator::GreaterThanOrEqual, date);

    assert_eq!(
        params(&query).get("$where"),
        Some("datum_eerste_toelating_dt >= '2024-07-01T10:00:00.000'")
    );
}

#[test]
fn where_in_emits_comma_separated_list() {
    let query = empty().where_in(F::LicensePlate, ["AB-12-CD", "XY-34-ZW"]);

    assert_eq!(
        params(&query).get("$where"),
        Some("kenteken IN ('AB-12-CD', 'XY-34-ZW')")
    );
}

#[test]
fn select_order_group_and_limit_round_trip() {
    let query = empty()
        .select([F::Brand, F::CommercialName])
        .group_by([F::Brand])
        .order_by(F::Brand, SortDirection::Desc)
        .limit(50)
        .offset(100);

    let params = params(&query);
    assert_eq!(params.get("$select"), Some("merk, handelsbenaming"));
    assert_eq!(params.get("$group"), Some("merk"));
    assert_eq!(params.get("$order"), Some("merk DESC"));
    assert_eq!(params.get("$limit"), Some("50"));
    assert_eq!(params.get("$offset"), Some("100"));
}

#[test]
fn params_are_emitted_in_a_stable_order() {
    let query = empty()
        .offset(1)
        .limit(2)
        .order_by(F::Brand, SortDirection::Asc)
        .having_raw("count(*) > 1")
        .group_by([F::Brand])
        .where_eq(F::Brand, "AUDI")
        .search("polo")
        .select([F::Brand]);

    let params = params(&query);
    let keys: Vec<&str> = params.iter().map(|(key, _)| key).collect();
    assert_eq!(
        keys,
        [
            "$select", "$q", "$where", "$group", "$having", "$order", "$limit", "$offset"
        ]
    );
}

#[test]
fn count_aggregate_adds_a_select_expression() {
    let query = empty()
        .select([F::Brand])
        .count(None, "total")
        .group_by([F::Brand]);

    assert_eq!(
        params(&query).get("$select"),
        Some("merk, count(*) AS total")
    );
}

#[test]
fn count_of_a_field_uses_the_rdw_key() {
    let query = empty().count(Some(F::Brand), "brands");

    assert_eq!(params(&query).get("$select"), Some("count(merk) AS brands"));
}

#[test]
fn select_is_idempotent_for_the_same_field() {
    let query = empty()
        .select([F::PrimaryColor])
        .select([F::PrimaryColor])
        .select([F::PrimaryColor, F::Brand]);

    assert_eq!(params(&query).get("$select"), Some("eerste_kleur, merk"));
}

#[test]
fn group_by_is_idempotent_for_the_same_field() {
    let query = empty()
        .select([F::Brand])
        .group_by([F::Brand])
        .group_by([F::Brand]);

    assert_eq!(params(&query).get("$group"), Some("merk"));
}

#[test]
fn group_by_raw_appends_an_arbitrary_soql_expression() {
    let query = empty()
        .select_raw("date_trunc_ym(datum_tenaamstelling_dt)", Some("bucket"))
        .group_by([F::Brand])
        .group_by_raw("date_trunc_ym(datum_tenaamstelling_dt)");

    assert_eq!(
        params(&query).get("$group"),
        Some("merk, date_trunc_ym(datum_tenaamstelling_dt)")
    );
}

#[test]
fn group_by_raw_is_idempotent_for_the_same_expression() {
    let query = empty()
        .select_raw("date_trunc_y(datum_tenaamstelling_dt)", Some("bucket"))
        .group_by_raw("date_trunc_y(datum_tenaamstelling_dt)")
        .group_by_raw("date_trunc_y(datum_tenaamstelling_dt)");

    assert_eq!(
        params(&query).get("$group"),
        Some("date_trunc_y(datum_tenaamstelling_dt)")
    );
}

#[test]
fn where_like_emits_a_sql_like_clause_with_quoted_pattern() {
    let query = empty().where_like(F::CommercialName, "UP%");

    assert_eq!(
        params(&query).get("$where"),
        Some("handelsbenaming LIKE 'UP%'")
    );
}

#[test]
fn where_starts_with_emits_the_soql_starts_with_function() {
    let query = empty().where_starts_with(F::CommercialName, "UP");

    assert_eq!(
        params(&query).get("$where"),
        Some("starts_with(handelsbenaming, 'UP')")
    );
}

#[test]
fn where_contains_emits_the_soql_contains_function() {
    let query = empty().where_contains(F::CommercialName, "GTI");

    assert_eq!(
        params(&query).get("$where"),
        Some("contains(handelsbenaming, 'GTI')")
    );
}

#[test]
fn text_predicates_escape_single_quotes_in_the_value() {
    let query = empty().where_starts_with(F::CommercialName, "L'EX");

    assert_eq!(
        params(&query).get("$where"),
        Some("starts_with(handelsbenaming, 'L''EX')")
    );
}

#[test]
fn where_not_in_emits_a_not_in_clause() {
    let query = empty().where_not_in(F::Brand, ["VOLKSWAGEN", "AUDI"]);

    assert_eq!(
        params(&query).get("$where"),
        Some("merk NOT IN ('VOLKSWAGEN', 'AUDI')")
    );
}

#[test]
fn where_not_in_rejects_an_empty_list() {
    let query = empty().where_not_in(F::Brand, Vec::<&str>::new());

    assert!(invalid_message(&query).contains("non-empty value list"));
}

#[test]
fn where_null_and_where_not_null_emit_is_null_clauses() {
    let query = empty()
        .where_null(F::ApkExpiryDate)
        .where_not_null(F::FirstAdmissionDate);

    assert_eq!(
        params(&query).get("$where"),
        Some("(vervaldatum_apk_dt IS NULL) AND (datum_eerste_toelating_dt IS NOT NULL)")
    );
}

#[test]
fn where_between_emits_a_between_clause_with_encoded_values() {
    let query = empty().where_between(F::SeatCount, 2, 5);

    assert_eq!(
        params(&query).get("$where"),
        Some("aantal_zitplaatsen BETWEEN 2 AND 5")
    );
}

#[test]
fn where_between_encodes_dates_as_datetime_literals() {
    let from = Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap();
    let to = Utc.with_ymd_and_hms(2024, 12, 31, 0, 0, 0).unwrap();
    let query =
        empty()
            .where_eq(F::Brand, "VOLKSWAGEN")
            .where_between(F::FirstAdmissionDate, from, to);

    assert_eq!(
        params(&query).get("$where"),
        Some(
            "(merk = 'VOLKSWAGEN') AND (datum_eerste_toelating_dt BETWEEN '2020-01-01T00:00:00.000' \
             AND '2024-12-31T00:00:00.000')"
        )
    );
}

#[test]
fn where_not_between_emits_a_not_between_clause() {
    let query = empty().where_not_between(F::SeatCount, 2, 5);

    assert_eq!(
        params(&query).get("$where"),
        Some("aantal_zitplaatsen NOT BETWEEN 2 AND 5")
    );
}

#[test]
fn where_any_joins_inner_clauses_with_or() {
    let query = empty().where_eq(F::Brand, "VOLKSWAGEN").where_any(|q| {
        q.where_starts_with(F::CommercialName, "GTI")
            .where_contains(F::CommercialName, "R32")
    });

    assert_eq!(
        params(&query).get("$where"),
        Some(
            "(merk = 'VOLKSWAGEN') AND ((starts_with(handelsbenaming, 'GTI')) OR (contains(handelsbenaming, 'R32')))"
        )
    );
}

#[test]
fn where_any_with_a_single_inner_clause_does_not_wrap_in_or_parens() {
    let query = empty().where_any(|q| q.where_eq(F::Brand, "AUDI"));

    assert_eq!(params(&query).get("$where"), Some("merk = 'AUDI'"));
}

#[test]
fn where_any_rejects_an_empty_callback() {
    let query = empty().where_any(|q| q);

    assert!(invalid_message(&query).contains("at least one where clause"));
}

#[test]
fn where_any_propagates_errors_from_the_callback() {
    let query = empty().where_any(|q| q.limit(0));

    assert!(invalid_message(&query).contains("limit must be >= 1"));
}

#[test]
fn aggregate_helpers_add_alias_select_expressions() {
    let query = empty()
        .sum(F::SeatCount, "total_seats")
        .avg(F::SeatCount, "avg_seats")
        .min(F::SeatCount, "min_seats")
        .max(F::SeatCount, "max_seats")
        .count_distinct(F::Brand, "brand_variants");

    assert_eq!(
        params(&query).get("$select"),
        Some(
            "sum(aantal_zitplaatsen) AS total_seats, avg(aantal_zitplaatsen) AS avg_seats, \
             min(aantal_zitplaatsen) AS min_seats, max(aantal_zitplaatsen) AS max_seats, \
             count(distinct merk) AS brand_variants"
        )
    );
}

#[test]
fn having_raw_emits_a_having_clause() {
    let query = empty()
        .select([F::Brand])
        .count(None, "n")
        .group_by([F::Brand])
        .having_raw("count(*) > 100");

    assert_eq!(params(&query).get("$having"), Some("count(*) > 100"));
}

#[test]
fn distinct_prepends_distinct_to_the_select_clause() {
    let query = empty().select([F::Brand]).distinct();

    assert_eq!(params(&query).get("$select"), Some("distinct merk"));
}

#[test]
fn distinct_without_a_select_is_an_error() {
    let query = empty().distinct();

    assert!(invalid_message(&query).contains("distinct() requires"));
}

#[test]
fn where_not_wraps_a_sub_group_in_not() {
    let query = empty().where_not(|q| {
        q.where_eq(F::Brand, "VOLKSWAGEN")
            .where_starts_with(F::CommercialName, "UP")
    });

    assert_eq!(
        params(&query).get("$where"),
        Some("NOT ((merk = 'VOLKSWAGEN') AND (starts_with(handelsbenaming, 'UP')))")
    );
}

#[test]
fn where_not_with_where_any_inside_negates_an_or_group() {
    let query =
        empty().where_not(|q| q.where_any(|q| q.where_eq(F::Brand, "A").where_eq(F::Brand, "B")));

    assert_eq!(
        params(&query).get("$where"),
        Some("NOT ((merk = 'A') OR (merk = 'B'))")
    );
}

#[test]
fn search_sets_the_full_text_q_parameter() {
    let query = empty()
        .where_eq(F::Brand, "VOLKSWAGEN")
        .search("polo bluemotion");

    let params = params(&query);
    assert_eq!(params.get("$q"), Some("polo bluemotion"));
    assert_eq!(params.get("$where"), Some("merk = 'VOLKSWAGEN'"));
}

#[test]
fn search_rejects_a_whitespace_only_query() {
    let query = empty().search("   ");

    assert!(invalid_message(&query).contains("non-empty"));
}

#[tokio::test]
async fn exists_returns_true_when_a_row_is_returned() {
    let (query, transport) = builder(vec![json_response(&json!([{"kenteken": "AB-123-C"}]))]);

    assert!(query.exists().await.unwrap());
    assert_eq!(transport.last().query_value("$limit"), Some("1"));
}

#[tokio::test]
async fn exists_returns_false_on_an_empty_response() {
    let (query, _) = builder(vec![HttpResponse::new(200, "[]")]);

    assert!(!query.exists().await.unwrap());
}

#[tokio::test]
async fn pluck_returns_a_list_of_cast_values_for_one_field() {
    let (query, transport) = builder(vec![HttpResponse::new(200, fixture("seat_counts.json"))]);

    let seats = query.pluck(F::SeatCount).await.unwrap();

    assert_eq!(
        seats,
        [
            FieldValue::Integer(5),
            FieldValue::Integer(7),
            FieldValue::Null
        ]
    );
    assert_eq!(
        transport.last().query_value("$select"),
        Some("aantal_zitplaatsen")
    );
}

#[tokio::test]
async fn pluck_of_a_date_field_returns_dates() {
    let (query, _) = builder(vec![json_response(
        &json!([{"vervaldatum_apk_dt": "2026-11-03T00:00:00.000"}]),
    )]);

    let dates = query.pluck(F::ApkExpiryDate).await.unwrap();

    assert_eq!(
        dates,
        [FieldValue::Date(
            Utc.with_ymd_and_hms(2026, 11, 3, 0, 0, 0).unwrap()
        )]
    );
}

#[test]
fn raw_escape_hatches_are_passed_through_unchanged() {
    let query = empty()
        .where_raw("datum_eerste_toelating_dt < '1992-01-01T00:00:00.000'")
        .select_raw("count(distinct handelsbenaming)", Some("variants"));

    let params = params(&query);
    assert_eq!(
        params.get("$where"),
        Some("datum_eerste_toelating_dt < '1992-01-01T00:00:00.000'")
    );
    assert_eq!(
        params.get("$select"),
        Some("count(distinct handelsbenaming) AS variants")
    );
}

#[test]
fn order_by_raw_appends_verbatim() {
    let query = empty()
        .order_by(F::Brand, SortDirection::Asc)
        .order_by_raw("n DESC");

    assert_eq!(params(&query).get("$order"), Some("merk ASC, n DESC"));
}

#[test]
fn builder_is_immutable_each_call_returns_a_new_instance() {
    let first = empty();
    let second = first.where_eq(F::Brand, "VOLKSWAGEN");

    assert!(params(&first).is_empty());
    assert!(params(&second).get("$where").is_some());
}

#[tokio::test]
async fn get_hydrates_response_rows_into_record_instances() {
    let (query, _) = builder(vec![HttpResponse::new(200, fixture("vehicle_page.json"))]);

    let vehicles = query.where_eq(F::Brand, "VOLKSWAGEN").get().await.unwrap();

    assert_eq!(vehicles.len(), 1);
    assert_eq!(vehicles[0].license_plate.as_deref(), Some("AB-123-C"));
    assert_eq!(vehicles[0].seat_count, Some(5));
    assert_eq!(vehicles[0].can_be_transferred, Some(true));
    assert_eq!(
        vehicles[0].registration_date.unwrap().to_rfc3339(),
        "2022-09-30T00:00:00+00:00"
    );
}

#[tokio::test]
async fn first_appends_a_limit_of_one() {
    let (query, transport) = builder(vec![json_response(&json!([{"kenteken": "AB-123-C"}]))]);

    let vehicle = query.first().await.unwrap();

    assert_eq!(vehicle.unwrap().license_plate.as_deref(), Some("AB-123-C"));
    assert_eq!(transport.last().query_value("$limit"), Some("1"));
}

#[tokio::test]
async fn first_returns_none_on_empty_response() {
    let (query, _) = builder(vec![HttpResponse::new(200, "[]")]);

    assert!(query.first().await.unwrap().is_none());
}

#[tokio::test]
async fn iterate_pages_through_results_lazily() {
    let (query, transport) = builder(vec![
        HttpResponse::new(200, fixture("plates_page_one.json")),
        HttpResponse::new(200, fixture("plates_page_two.json")),
    ]);

    let mut iterator = query.iterate(2);
    let mut collected = Vec::new();
    while let Some(vehicle) = iterator.next().await {
        collected.push(vehicle.unwrap().license_plate.unwrap());
    }

    assert_eq!(collected, ["AA-1", "AA-2", "AA-3"]);
    assert_eq!(transport.count(), 2);
    assert_eq!(transport.at(0).query_value("$limit"), Some("2"));
    assert_eq!(transport.at(0).query_value("$offset"), Some("0"));
    assert_eq!(transport.at(1).query_value("$limit"), Some("2"));
    assert_eq!(transport.at(1).query_value("$offset"), Some("2"));
}

#[tokio::test]
async fn iterate_fetches_lazily() {
    let (query, transport) = builder(vec![HttpResponse::new(
        200,
        fixture("plates_page_one.json"),
    )]);

    let mut iterator = query.iterate(2);
    assert_eq!(transport.count(), 0);
    iterator.next().await.unwrap().unwrap();
    assert_eq!(transport.count(), 1);
}

#[tokio::test]
async fn iterate_respects_a_pre_set_outer_offset() {
    let (query, transport) = builder(vec![json_response(&json!([{"kenteken": "AA-1"}]))]);

    let records = query.offset(50).iterate(10).try_collect().await.unwrap();

    assert_eq!(records.len(), 1);
    assert_eq!(transport.last().query_value("$offset"), Some("50"));
    assert_eq!(transport.last().query_value("$limit"), Some("10"));
}

#[tokio::test]
async fn iterate_stops_when_hard_limit_is_reached() {
    let (query, transport) = builder(vec![HttpResponse::new(
        200,
        fixture("plates_page_one.json"),
    )]);

    let records = query.limit(2).iterate(10).try_collect().await.unwrap();

    assert_eq!(records.len(), 2);
    assert_eq!(
        transport.count(),
        1,
        "A second page should not be requested once limit is reached."
    );
}

#[tokio::test]
async fn iterate_rejects_a_zero_page_size() {
    let (query, transport) = builder(vec![]);

    let error = query.iterate(0).try_collect().await.unwrap_err();

    assert!(error.to_string().contains("pageSize must be > 0"));
    assert_eq!(transport.count(), 0);
}

#[tokio::test]
async fn iterate_surfaces_request_errors_once() {
    let (query, _) = builder(vec![HttpResponse::new(500, "boom")]);

    let mut iterator = query.iterate(10);

    assert!(matches!(
        iterator.next().await,
        Some(Err(Error::Http { status: 500, .. }))
    ));
    assert!(iterator.next().await.is_none());
}

#[test]
fn operator_parsing_rejects_unknown_operators() {
    let error = "); DROP".parse::<Operator>().unwrap_err();

    assert!(
        error
            .to_string()
            .contains("Operator \"); DROP\" is not allowed")
    );
    for allowed in ["=", "!=", "<>", "<", "<=", ">", ">=", "LIKE", "NOT LIKE"] {
        assert_eq!(allowed.parse::<Operator>().unwrap().as_str(), allowed);
    }
}

#[test]
fn where_op_emits_the_operator() {
    let query = empty().where_op(F::SeatCount, Operator::LessThan, 4);

    assert_eq!(params(&query).get("$where"), Some("aantal_zitplaatsen < 4"));
}

#[test]
fn where_rejects_non_finite_floats() {
    let query = empty().where_eq(F::Length, f64::INFINITY);

    assert!(invalid_message(&query).contains("NAN or INF"));
}

#[test]
fn where_accepts_finite_floats() {
    let query = empty().where_eq(F::Length, 4.5);

    assert_eq!(params(&query).get("$where"), Some("lengte = 4.5"));
}

#[test]
fn select_raw_alias_must_be_a_simple_identifier() {
    let query = empty().select_raw("count(*)", Some("weird alias-with-stuff"));

    assert!(invalid_message(&query).contains("Alias \"weird alias-with-stuff\" must match"));
}

#[test]
fn select_raw_accepts_a_well_formed_alias() {
    let query = empty().select_raw("count(*)", Some("total_count"));

    assert_eq!(
        params(&query).get("$select"),
        Some("count(*) AS total_count")
    );
}

#[test]
fn select_raw_alias_cannot_start_with_a_digit() {
    assert!(invalid_message(&empty().select_raw("count(*)", Some("1n"))).contains("must match"));
    assert!(invalid_message(&empty().select_raw("count(*)", Some(""))).contains("must match"));
}

#[test]
fn where_in_rejects_an_empty_list() {
    let query = empty().where_in(F::LicensePlate, Vec::<&str>::new());

    assert!(invalid_message(&query).contains("non-empty value list"));
}

#[test]
fn limit_must_be_at_least_one() {
    let query = empty().limit(0);

    assert!(invalid_message(&query).contains("limit must be >= 1"));
}

#[test]
fn the_first_error_wins_and_later_calls_do_not_hide_it() {
    let query = empty().limit(0).search("   ").where_eq(F::Brand, "AUDI");

    assert!(invalid_message(&query).contains("limit must be >= 1"));
}

#[tokio::test]
async fn execution_methods_report_a_deferred_error_without_a_request() {
    let (query, transport) = builder(vec![]);

    let error = query.limit(0).get().await.unwrap_err();

    assert!(matches!(error, Error::InvalidQuery(_)));
    assert_eq!(transport.count(), 0);
}

#[tokio::test]
async fn get_projection_returns_raw_rows() {
    let (query, _) = builder(vec![json_response(
        &json!([{"merk": "VOLKSWAGEN", "count": "3"}]),
    )]);

    let rows = query
        .select([F::Brand])
        .count(None, "count")
        .group_by([F::Brand])
        .get_projection()
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["merk"], "VOLKSWAGEN");
    assert_eq!(rows[0]["count"], "3");
}

#[test]
fn fields_from_other_datasets_have_their_own_enum_types() {
    let (rdw, _) = common::rdw(vec![]);
    let query = rdw
        .registered_vehicle_fuels()
        .where_eq(RegisteredVehicleFuelField::FuelDescription, "Benzine");

    assert_eq!(
        params(&query).get("$where"),
        Some("brandstof_omschrijving = 'Benzine'")
    );
}
