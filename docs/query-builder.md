---
title: Query builder
weight: 5
---

`QueryBuilder<R>` is a fluent SoQL builder bound to one dataset and generic over its record type, so `rdw.registered_vehicles().first().await?` is an `Option<RegisteredVehicle>`.

The builder is immutable: every method returns a modified clone. You can share a partially built query across functions safely.

```rust,no_run
use chrono::{TimeZone, Utc};
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::{Rdw, SortDirection};

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rdw = Rdw::new();
let from = Utc.with_ymd_and_hms(2020, 1, 1, 0, 0, 0).unwrap();
let to = Utc.with_ymd_and_hms(2024, 12, 31, 0, 0, 0).unwrap();

let builder = rdw
    .registered_vehicles()
    .where_eq(F::Brand, "VOLKSWAGEN")
    .where_in(F::VehicleType, ["Personenauto", "Bedrijfsauto"])
    .where_between(F::FirstAdmissionDate, from, to)
    .select([F::LicensePlate, F::Brand, F::CommercialName])
    .order_by(F::RegistrationDate, SortDirection::Desc)
    .limit(25);

let vehicles = builder.get().await?;
let first = builder.first().await?;
let any = builder.exists().await?;
let plates = builder.pluck(F::LicensePlate).await?;
# let _ = (vehicles, first, any, plates);
# Ok(())
# }
```

## Typed fields

Every field argument is a case of the dataset's generated field enum: `RegisteredVehicleField`, `RegisteredVehicleFuelField`, and so on. PascalCase variant names map to the RDW key, so `RegisteredVehicleField::CommercialName` is `handelsbenaming`.

The builder's record type decides which enum it accepts, so using a field from another dataset does not compile:

```rust,compile_fail,E0308
use rdw_opendata::fields::RegisteredVehicleFuelField;
use rdw_opendata::Rdw;

let rdw = Rdw::new();
let _ = rdw
    .registered_vehicles()
    .where_eq(RegisteredVehicleFuelField::FuelDescription, "Benzine");
```

## Where predicates

| Method | Emits | Notes |
|---|---|---|
| `where_eq(field, value)` | `field = value` | Booleans become `'Ja'`/`'Nee'` on indicator fields. |
| `where_op(field, operator, value)` | `field op value` | `Operator` is one of `=`, `!=`, `<>`, `<`, `<=`, `>`, `>=`, `LIKE`, `NOT LIKE`. `"...".parse::<Operator>()` rejects anything else. |
| `where_in(field, values)` | `field IN (...)` | Rejects an empty list. |
| `where_not_in(field, values)` | `field NOT IN (...)` | |
| `where_null(field)` / `where_not_null(field)` | `field IS [NOT] NULL` | |
| `where_between(field, min, max)` | `field BETWEEN x AND y` | Dates become Socrata datetime literals. |
| `where_not_between(field, min, max)` | `field NOT BETWEEN x AND y` | |
| `where_like(field, pattern)` | `field LIKE '...'` | SQL `%` wildcards, case-sensitive. |
| `where_starts_with(field, prefix)` | `starts_with(field, '...')` | Case-sensitive. |
| `where_contains(field, substring)` | `contains(field, '...')` | Case-insensitive per Socrata. |
| `where_any(\|q\| ...)` | `(a) OR (b)` | OR group. The closure takes and returns a builder. |
| `where_not(\|q\| ...)` | `NOT ((a) AND (b))` | Combine with `where_any` inside for `NOT (a OR b)`. |
| `where_raw(expression)` | passes through | Use RDW field keys, not English names. |
| `search(query)` | sets `$q` | Full-text search. Whitespace tokenized, rows must contain every token. |

There is no `null` value to pass to `where_eq`, so a comparison against null cannot be written by accident. Use `where_null`.

## Selection, ordering, pagination

| Method | Emits | Notes |
|---|---|---|
| `select([fields])` | `$select` | Chained calls accumulate. Repeating a field is idempotent. |
| `select_raw(expr, alias)` | appends to `$select` | Aliases must match `[A-Za-z_][A-Za-z0-9_]*`. |
| `group_by([fields])` | `$group` | Idempotent for the same field. |
| `group_by_raw(expr)` | appends to `$group` | For example `date_trunc_ym(datum_eerste_toelating_dt)`. |
| `order_by(field, direction)` | `$order` | `SortDirection::Asc` or `Desc`. |
| `order_by_raw(expr)` | appends to `$order` | For example `n DESC`. |
| `limit(n)` | `$limit` | Must be at least 1. |
| `offset(n)` | `$offset` | |

## Aggregates and projections

Combine these with `group_by` and `get_projection`:

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rdw = Rdw::new();

let top = rdw
    .registered_vehicles()
    .select([F::Brand])
    .count(None, "n")
    .min(F::SeatCount, "min_seats")
    .max(F::SeatCount, "max_seats")
    .group_by([F::Brand])
    .having_raw("count(*) > 100000")
    .order_by_raw("n DESC")
    .limit(5)
    .get_projection()
    .await?;
# let _ = top;
# Ok(())
# }
```

| Method | Emits |
|---|---|
| `count(None, alias)` / `count(Some(field), alias)` | `count(*)` / `count(field)` |
| `count_distinct(field, alias)` | `count(distinct field)` |
| `sum`, `avg`, `min`, `max` `(field, alias)` | `sum(field)`, ... |
| `distinct()` | prepends `distinct ` to `$select`. Requires a select. |
| `having_raw(expr)` | sets `$having` |

## Executing the query

| Method | Returns | Notes |
|---|---|---|
| `get()` | `Vec<R>` | One page, hydrated. |
| `first()` | `Option<R>` | Adds `$limit=1`. |
| `exists()` | `bool` | Single-row probe, skips hydration. |
| `pluck(field)` | `Vec<FieldValue>` | One column's values, cast like the records. |
| `iterate(page_size)` | `RecordIter<R>` | Pages lazily. An outer `limit` is a hard ceiling. |
| `get_projection()` | `Vec<Row>` | Raw rows for aggregate and grouped queries. |
| `to_soql_params()` | `Result<SoqlParams>` | The exact `$select`/`$where`/... that will be sent. |

## Invalid arguments

Builder methods keep the chain going and never panic. The first invalid argument (an empty `where_in` list, a bad alias, a zero limit, `distinct()` without a select) is remembered and returned by `to_soql_params` and by every method that executes the query, as `Error::InvalidQuery`. No request is made.

## Booleans

Fields backed by RDW's `Ja`/`Nee` text values are `bool` in records and in where clauses:

```rust
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

let params = Rdw::new()
    .registered_vehicles()
    .where_eq(F::CanBeTransferred, true)
    .where_eq(F::HasOpenRecall, false)
    .to_soql_params()
    .unwrap();

assert_eq!(
    params.get("$where"),
    Some("(tenaamstellen_mogelijk = 'Ja') AND (openstaande_terugroepactie_indicator = 'Nee')")
);
```

## Dates

Calendar-date fields hydrate to `DateTime<Utc>` at midnight UTC. Any chrono `DateTime` you pass is normalized to UTC and serialized as a Socrata datetime literal:

```rust
use chrono::{DateTime, TimeZone, Utc};
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::{Operator, Rdw};

let from = Utc.with_ymd_and_hms(1991, 1, 1, 0, 0, 0).unwrap();
let amsterdam = DateTime::parse_from_rfc3339("1992-01-01T01:00:00+01:00").unwrap();

let params = Rdw::new()
    .registered_vehicles()
    .where_op(F::FirstAdmissionDate, Operator::GreaterThanOrEqual, from)
    .where_op(F::FirstAdmissionDate, Operator::LessThan, amsterdam)
    .to_soql_params()
    .unwrap();

assert_eq!(
    params.get("$where"),
    Some(
        "(datum_eerste_toelating_dt >= '1991-01-01T00:00:00.000') AND \
         (datum_eerste_toelating_dt < '1992-01-01T00:00:00.000')"
    )
);
```

## Raw SoQL escape hatch

For expressions the typed API does not model, such as `date_extract`, `lower`, geospatial predicates or `CASE`, fall back to `where_raw`, `select_raw`, `order_by_raw` and `having_raw`. Raw fragments take RDW field keys, not English names:

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rows = Rdw::new()
    .registered_vehicles()
    .where_eq(F::Brand, "VOLKSWAGEN")
    .where_raw("date_extract_y(datum_eerste_toelating_dt) = 2020")
    .get_projection()
    .await?;
# let _ = rows;
# Ok(())
# }
```

## Pagination

`get()` issues one request and returns one page. For large result sets use `iterate`, which pages internally and yields hydrated records lazily:

```rust,no_run
use rdw_opendata::fields::RegisteredVehicleField as F;
use rdw_opendata::Rdw;

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), rdw_opendata::Error> {
let rdw = Rdw::new();
let mut vehicles = rdw
    .registered_vehicles()
    .where_eq(F::Brand, "VOLKSWAGEN")
    .iterate(1000);

while let Some(vehicle) = vehicles.next().await {
    let vehicle = vehicle?;
    println!("{:?}", vehicle.license_plate);
}
# Ok(())
# }
```

An outer `limit(n)` is respected as a hard ceiling and an outer `offset(n)` as the start of the window.
