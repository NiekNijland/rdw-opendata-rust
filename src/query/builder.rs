use std::collections::VecDeque;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use chrono::Utc;

use super::{Operator, SoqlParams, Value};
use crate::client::SocrataClient;
use crate::data::{Field, FieldValue, Record, Row, cast};
use crate::error::{Error, Result};
use crate::schema::CastType;

/// Sort direction for [`QueryBuilder::order_by`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDirection {
    /// Ascending, the SoQL default.
    #[default]
    Asc,
    /// Descending.
    Desc,
}

impl SortDirection {
    /// The SoQL keyword.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Asc => "ASC",
            Self::Desc => "DESC",
        }
    }
}

/// Fluent SoQL builder bound to a single dataset and generic over its record type.
///
/// Typed methods accept cases of the dataset's generated field enum
/// (`R::Field`) and translate them to RDW field keys at request time. Raw
/// escape hatches (`where_raw`, `select_raw`, `group_by_raw`, `order_by_raw`,
/// `having_raw`) take SoQL expressions verbatim and must use RDW field keys,
/// not English names.
///
/// The builder is immutable: every method returns a modified clone, so a
/// partially built query can be shared and reused.
///
/// Invalid arguments (an empty `where_in` list, a bad alias, a zero limit)
/// do not panic and do not break the chain. The first error is remembered and
/// reported by [`to_soql_params`](Self::to_soql_params) and by every method
/// that executes the query.
///
/// ```no_run
/// use rdw_opendata::{Rdw, SortDirection};
/// use rdw_opendata::fields::RegisteredVehicleField;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), rdw_opendata::Error> {
/// let rdw = Rdw::new();
/// let vehicles = rdw
///     .registered_vehicles()
///     .where_eq(RegisteredVehicleField::CommercialName, "POLO")
///     .where_eq(RegisteredVehicleField::CanBeTransferred, true)
///     .order_by(RegisteredVehicleField::RegistrationDate, SortDirection::Desc)
///     .limit(10)
///     .get()
///     .await?;
/// for vehicle in vehicles {
///     println!("{:?} {:?}", vehicle.license_plate, vehicle.brand);
/// }
/// # Ok(())
/// # }
/// ```
pub struct QueryBuilder<R: Record> {
    client: Arc<SocrataClient>,
    wheres: Vec<String>,
    selects: Vec<String>,
    groups: Vec<String>,
    orders: Vec<String>,
    limit: Option<u64>,
    offset: Option<u64>,
    having: Option<String>,
    distinct: bool,
    full_text_search: Option<String>,
    error: Option<Error>,
    record: PhantomData<fn() -> R>,
}

impl<R: Record> Clone for QueryBuilder<R> {
    fn clone(&self) -> Self {
        Self {
            client: Arc::clone(&self.client),
            wheres: self.wheres.clone(),
            selects: self.selects.clone(),
            groups: self.groups.clone(),
            orders: self.orders.clone(),
            limit: self.limit,
            offset: self.offset,
            having: self.having.clone(),
            distinct: self.distinct,
            full_text_search: self.full_text_search.clone(),
            error: self.error.clone(),
            record: PhantomData,
        }
    }
}

impl<R: Record> fmt::Debug for QueryBuilder<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QueryBuilder")
            .field("dataset", &R::schema().dataset_id)
            .field("wheres", &self.wheres)
            .field("selects", &self.selects)
            .field("groups", &self.groups)
            .field("orders", &self.orders)
            .field("limit", &self.limit)
            .field("offset", &self.offset)
            .field("having", &self.having)
            .field("distinct", &self.distinct)
            .field("full_text_search", &self.full_text_search)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

fn quote_string(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn push_unique(list: &mut Vec<String>, key: &str) {
    if !list.iter().any(|existing| existing == key) {
        list.push(key.to_owned());
    }
}

fn is_valid_alias(alias: &str) -> bool {
    let mut characters = alias.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

fn join_group(clauses: &[String], glue: &str) -> String {
    match clauses {
        [only] => only.clone(),
        _ => format!("({})", clauses.join(&format!(") {glue} ("))),
    }
}

impl<R: Record> QueryBuilder<R> {
    /// Creates an empty builder for `R`'s dataset. Prefer the typed methods on [`Rdw`](crate::Rdw).
    #[must_use]
    pub fn new(client: Arc<SocrataClient>) -> Self {
        Self {
            client,
            wheres: Vec::new(),
            selects: Vec::new(),
            groups: Vec::new(),
            orders: Vec::new(),
            limit: None,
            offset: None,
            having: None,
            distinct: false,
            full_text_search: None,
            error: None,
            record: PhantomData,
        }
    }

    fn chain<S: FnOnce(&mut Self) -> Result<()>>(&self, apply: S) -> Self {
        let mut next = self.clone();
        if next.error.is_none()
            && let Err(error) = apply(&mut next)
        {
            next.error = Some(error);
        }
        next
    }

    fn invalid<S: Into<String>>(message: S) -> Error {
        Error::InvalidQuery(message.into())
    }

    fn encode_value(field: R::Field, value: &Value) -> Result<String> {
        Ok(match value {
            Value::Boolean(flag) if field.cast_type() == CastType::Boolean => {
                quote_string(if *flag { "Ja" } else { "Nee" })
            }
            Value::Boolean(flag) => flag.to_string(),
            Value::DateTime(moment) => quote_string(
                &moment
                    .with_timezone(&Utc)
                    .format("%Y-%m-%dT%H:%M:%S.000")
                    .to_string(),
            ),
            Value::Float(number) if !number.is_finite() => {
                return Err(Self::invalid("where() does not accept NAN or INF."));
            }
            Value::Float(number) => number.to_string(),
            Value::Integer(number) => number.to_string(),
            Value::String(text) => quote_string(text),
        })
    }

    /// Adds `field = value`.
    ///
    /// Booleans on `Ja`/`Nee` fields are translated, dates are serialized as
    /// Socrata datetime literals in UTC. Use [`where_null`](Self::where_null)
    /// for null comparisons.
    #[must_use]
    pub fn where_eq<S: Into<Value>>(&self, field: R::Field, value: S) -> Self {
        self.where_op(field, Operator::Equal, value)
    }

    /// Adds `field <operator> value`.
    #[must_use]
    pub fn where_op<S: Into<Value>>(&self, field: R::Field, operator: Operator, value: S) -> Self {
        let value = value.into();
        self.chain(|next| {
            let clause = format!(
                "{} {} {}",
                field.rdw_key(),
                operator,
                Self::encode_value(field, &value)?
            );
            next.wheres.push(clause);
            Ok(())
        })
    }

    fn where_list(&self, field: R::Field, values: &[Value], keyword: &str, name: &str) -> Self {
        self.chain(|next| {
            if values.is_empty() {
                return Err(Self::invalid(format!(
                    "{name} requires a non-empty value list."
                )));
            }
            let encoded = values
                .iter()
                .map(|value| Self::encode_value(field, value))
                .collect::<Result<Vec<_>>>()?;
            next.wheres.push(format!(
                "{} {keyword} ({})",
                field.rdw_key(),
                encoded.join(", ")
            ));
            Ok(())
        })
    }

    /// Adds `field IN (...)`. Rejects an empty list.
    #[must_use]
    pub fn where_in<V: Into<Value>, S: IntoIterator<Item = V>>(
        &self,
        field: R::Field,
        values: S,
    ) -> Self {
        self.where_list(
            field,
            &values.into_iter().map(Into::into).collect::<Vec<_>>(),
            "IN",
            "whereIn",
        )
    }

    /// Adds `field NOT IN (...)`. Rejects an empty list.
    #[must_use]
    pub fn where_not_in<V: Into<Value>, S: IntoIterator<Item = V>>(
        &self,
        field: R::Field,
        values: S,
    ) -> Self {
        self.where_list(
            field,
            &values.into_iter().map(Into::into).collect::<Vec<_>>(),
            "NOT IN",
            "whereNotIn",
        )
    }

    /// Adds a raw SoQL predicate. Use RDW field keys, not English names.
    #[must_use]
    pub fn where_raw<S: Into<String>>(&self, expression: S) -> Self {
        let expression = expression.into();
        self.chain(|next| {
            next.wheres.push(expression);
            Ok(())
        })
    }

    /// SQL style `LIKE` with explicit `%` wildcards. Case-sensitive.
    #[must_use]
    pub fn where_like(&self, field: R::Field, pattern: &str) -> Self {
        self.where_raw(format!(
            "{} LIKE {}",
            field.rdw_key(),
            quote_string(pattern)
        ))
    }

    /// SoQL `starts_with()` prefix predicate. Case-sensitive.
    #[must_use]
    pub fn where_starts_with(&self, field: R::Field, prefix: &str) -> Self {
        self.where_raw(format!(
            "starts_with({}, {})",
            field.rdw_key(),
            quote_string(prefix)
        ))
    }

    /// SoQL `contains()` substring predicate. Case-insensitive per Socrata.
    #[must_use]
    pub fn where_contains(&self, field: R::Field, substring: &str) -> Self {
        self.where_raw(format!(
            "contains({}, {})",
            field.rdw_key(),
            quote_string(substring)
        ))
    }

    /// Adds `field IS NULL`.
    #[must_use]
    pub fn where_null(&self, field: R::Field) -> Self {
        self.where_raw(format!("{} IS NULL", field.rdw_key()))
    }

    /// Adds `field IS NOT NULL`.
    #[must_use]
    pub fn where_not_null(&self, field: R::Field) -> Self {
        self.where_raw(format!("{} IS NOT NULL", field.rdw_key()))
    }

    fn where_range(
        &self,
        field: R::Field,
        minimum: &Value,
        maximum: &Value,
        keyword: &str,
    ) -> Self {
        self.chain(|next| {
            let clause = format!(
                "{} {keyword} {} AND {}",
                field.rdw_key(),
                Self::encode_value(field, minimum)?,
                Self::encode_value(field, maximum)?
            );
            next.wheres.push(clause);
            Ok(())
        })
    }

    /// Adds `field BETWEEN minimum AND maximum`.
    #[must_use]
    pub fn where_between<S: Into<Value>, T: Into<Value>>(
        &self,
        field: R::Field,
        minimum: S,
        maximum: T,
    ) -> Self {
        self.where_range(field, &minimum.into(), &maximum.into(), "BETWEEN")
    }

    /// Adds `field NOT BETWEEN minimum AND maximum`.
    #[must_use]
    pub fn where_not_between<S: Into<Value>, T: Into<Value>>(
        &self,
        field: R::Field,
        minimum: S,
        maximum: T,
    ) -> Self {
        self.where_range(field, &minimum.into(), &maximum.into(), "NOT BETWEEN")
    }

    fn sub_clauses<S: FnOnce(Self) -> Self>(&self, callback: S, name: &str) -> Result<Vec<String>> {
        let result = callback(Self::new(Arc::clone(&self.client)));
        if let Some(error) = result.error {
            return Err(error);
        }
        if result.wheres.is_empty() {
            return Err(Self::invalid(format!(
                "{name} callback must add at least one where clause."
            )));
        }
        Ok(result.wheres)
    }

    /// OR-group of where clauses.
    ///
    /// The callback receives a fresh builder bound to the same dataset. Its
    /// chained clauses are combined with `OR` instead of the default `AND`.
    ///
    /// ```
    /// use rdw_opendata::Rdw;
    /// use rdw_opendata::fields::RegisteredVehicleField;
    ///
    /// let params = Rdw::new()
    ///     .registered_vehicles()
    ///     .where_any(|q| {
    ///         q.where_starts_with(RegisteredVehicleField::CommercialName, "GTI")
    ///             .where_contains(RegisteredVehicleField::CommercialName, "R32")
    ///     })
    ///     .to_soql_params()
    ///     .unwrap();
    /// assert_eq!(
    ///     params.get("$where"),
    ///     Some("(starts_with(handelsbenaming, 'GTI')) OR (contains(handelsbenaming, 'R32'))")
    /// );
    /// ```
    #[must_use]
    pub fn where_any<S: FnOnce(Self) -> Self>(&self, callback: S) -> Self {
        self.chain(|next| {
            let clauses = self.sub_clauses(callback, "whereAny")?;
            next.wheres.push(join_group(&clauses, "OR"));
            Ok(())
        })
    }

    /// NOT-wraps a group of where clauses. The callback's clauses are `AND`-joined
    /// inside the `NOT`; combine with [`where_any`](Self::where_any) inside for `NOT (a OR b)`.
    #[must_use]
    pub fn where_not<S: FnOnce(Self) -> Self>(&self, callback: S) -> Self {
        self.chain(|next| {
            let clauses = self.sub_clauses(callback, "whereNot")?;
            next.wheres
                .push(format!("NOT ({})", join_group(&clauses, "AND")));
            Ok(())
        })
    }

    /// Socrata full-text search across all string columns (`$q`).
    ///
    /// The query is tokenized by whitespace and rows must contain every token.
    #[must_use]
    pub fn search<S: Into<String>>(&self, query: S) -> Self {
        let query = query.into();
        self.chain(|next| {
            if query.trim().is_empty() {
                return Err(Self::invalid("search() requires a non-empty query."));
            }
            next.full_text_search = Some(query);
            Ok(())
        })
    }

    /// Selects fields. Repeating a field is idempotent, because RDW rejects a
    /// duplicated `$select` column with HTTP 400.
    #[must_use]
    pub fn select<S: IntoIterator<Item = R::Field>>(&self, fields: S) -> Self {
        let fields: Vec<R::Field> = fields.into_iter().collect();
        self.chain(|next| {
            for field in fields {
                push_unique(&mut next.selects, field.rdw_key());
            }
            Ok(())
        })
    }

    /// Appends an arbitrary SoQL projection, optionally aliased.
    ///
    /// Aliases must match `[A-Za-z_][A-Za-z0-9_]*`.
    #[must_use]
    pub fn select_raw(&self, expression: &str, alias: Option<&str>) -> Self {
        self.chain(|next| {
            let entry = match alias {
                Some(alias) if !is_valid_alias(alias) => {
                    return Err(Self::invalid(format!(
                        "Alias \"{alias}\" must match /^[A-Za-z_][A-Za-z0-9_]*$/ (letters, digits, underscore; not starting with a digit)."
                    )));
                }
                Some(alias) => format!("{expression} AS {alias}"),
                None => expression.to_owned(),
            };
            next.selects.push(entry);
            Ok(())
        })
    }

    /// Marks the projection as `DISTINCT`. Requires at least one `select` or
    /// `select_raw` call before the query is executed.
    #[must_use]
    pub fn distinct(&self) -> Self {
        self.chain(|next| {
            next.distinct = true;
            Ok(())
        })
    }

    /// Groups by fields. Idempotent for the same field.
    #[must_use]
    pub fn group_by<S: IntoIterator<Item = R::Field>>(&self, fields: S) -> Self {
        let fields: Vec<R::Field> = fields.into_iter().collect();
        self.chain(|next| {
            for field in fields {
                push_unique(&mut next.groups, field.rdw_key());
            }
            Ok(())
        })
    }

    /// Groups by an arbitrary SoQL expression such as `date_trunc_ym(datum_eerste_toelating_dt)`.
    ///
    /// Idempotent for string-equal expressions.
    #[must_use]
    pub fn group_by_raw(&self, expression: &str) -> Self {
        self.chain(|next| {
            if !next.groups.iter().any(|group| group == expression) {
                next.groups.push(expression.to_owned());
            }
            Ok(())
        })
    }

    /// Orders by a field.
    #[must_use]
    pub fn order_by(&self, field: R::Field, direction: SortDirection) -> Self {
        self.order_by_raw(&format!("{} {}", field.rdw_key(), direction.as_str()))
    }

    /// Orders by an arbitrary SoQL expression such as `count DESC`.
    #[must_use]
    pub fn order_by_raw(&self, expression: &str) -> Self {
        self.chain(|next| {
            next.orders.push(expression.to_owned());
            Ok(())
        })
    }

    /// Sets `$limit`. Must be at least 1.
    #[must_use]
    pub fn limit(&self, limit: u64) -> Self {
        self.chain(|next| {
            if limit < 1 {
                return Err(Self::invalid("limit must be >= 1."));
            }
            next.limit = Some(limit);
            Ok(())
        })
    }

    /// Sets `$offset`.
    #[must_use]
    pub fn offset(&self, offset: u64) -> Self {
        self.chain(|next| {
            next.offset = Some(offset);
            Ok(())
        })
    }

    /// Adds `count(*)` or `count(field)` to the projection under `alias`.
    #[must_use]
    pub fn count(&self, field: Option<R::Field>, alias: &str) -> Self {
        let expression = field.map_or_else(
            || "count(*)".to_owned(),
            |field| format!("count({})", field.rdw_key()),
        );
        self.select_raw(&expression, Some(alias))
    }

    /// Adds `count(distinct field)` to the projection under `alias`.
    #[must_use]
    pub fn count_distinct(&self, field: R::Field, alias: &str) -> Self {
        self.select_raw(&format!("count(distinct {})", field.rdw_key()), Some(alias))
    }

    /// Adds `sum(field)` to the projection under `alias`.
    #[must_use]
    pub fn sum(&self, field: R::Field, alias: &str) -> Self {
        self.select_raw(&format!("sum({})", field.rdw_key()), Some(alias))
    }

    /// Adds `avg(field)` to the projection under `alias`.
    #[must_use]
    pub fn avg(&self, field: R::Field, alias: &str) -> Self {
        self.select_raw(&format!("avg({})", field.rdw_key()), Some(alias))
    }

    /// Adds `min(field)` to the projection under `alias`.
    #[must_use]
    pub fn min(&self, field: R::Field, alias: &str) -> Self {
        self.select_raw(&format!("min({})", field.rdw_key()), Some(alias))
    }

    /// Adds `max(field)` to the projection under `alias`.
    #[must_use]
    pub fn max(&self, field: R::Field, alias: &str) -> Self {
        self.select_raw(&format!("max({})", field.rdw_key()), Some(alias))
    }

    /// Sets `$having`. Reference aggregate columns and the aliases you passed to
    /// `sum`, `avg` and friends, for example `count(*) > 100`.
    #[must_use]
    pub fn having_raw<S: Into<String>>(&self, expression: S) -> Self {
        let expression = expression.into();
        self.chain(|next| {
            next.having = Some(expression);
            Ok(())
        })
    }

    /// The `$select` / `$where` / ... parameters exactly as they will be sent,
    /// without performing the request.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidQuery`] when an earlier builder call received an argument it cannot encode, or when `distinct()` is used without a select.
    pub fn to_soql_params(&self) -> Result<SoqlParams> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        if self.distinct && self.selects.is_empty() {
            return Err(Self::invalid(
                "distinct() requires at least one select() or select_raw() call before the query is executed.",
            ));
        }
        let mut params = SoqlParams::new();
        if !self.selects.is_empty() {
            let select = self.selects.join(", ");
            params.insert(
                "$select",
                if self.distinct {
                    format!("distinct {select}")
                } else {
                    select
                },
            );
        }
        if let Some(query) = &self.full_text_search {
            params.insert("$q", query.clone());
        }
        if !self.wheres.is_empty() {
            params.insert("$where", join_group(&self.wheres, "AND"));
        }
        if !self.groups.is_empty() {
            params.insert("$group", self.groups.join(", "));
        }
        if let Some(having) = &self.having {
            params.insert("$having", having.clone());
        }
        if !self.orders.is_empty() {
            params.insert("$order", self.orders.join(", "));
        }
        if let Some(limit) = self.limit {
            params.insert("$limit", limit.to_string());
        }
        if let Some(offset) = self.offset {
            params.insert("$offset", offset.to_string());
        }
        Ok(params)
    }

    async fn fetch_rows(&self, params: &SoqlParams) -> Result<Vec<Row>> {
        self.client
            .get_rows(R::schema().dataset_id.as_str(), params)
            .await
    }

    /// Fetches one page of hydrated records.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) when the request fails or RDW answers with a non-success status.
    pub async fn get(&self) -> Result<Vec<R>> {
        let rows = self.fetch_rows(&self.to_soql_params()?).await?;
        Ok(rows.iter().map(R::from_row).collect())
    }

    /// Fetches the first matching record. Adds `$limit=1`.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) when the request fails or RDW answers with a non-success status.
    pub async fn first(&self) -> Result<Option<R>> {
        Ok(self.limit(1).get().await?.into_iter().next())
    }

    /// Whether at least one row matches. Issues a single-row request and skips hydration.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) when the request fails or RDW answers with a non-success status.
    pub async fn exists(&self) -> Result<bool> {
        Ok(!self.limit(1).get_projection().await?.is_empty())
    }

    /// One column's values, cast through the same rules the records use.
    ///
    /// Cheaper than hydrating full records for "every license plate" style queries.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) when the request fails or RDW answers with a non-success status.
    pub async fn pluck(&self, field: R::Field) -> Result<Vec<FieldValue>> {
        let rows = self.select([field]).get_projection().await?;
        Ok(rows
            .iter()
            .map(|row| cast::cast(field.cast_type(), row.get(field.rdw_key())))
            .collect())
    }

    /// Raw rows without hydration, for aggregates, grouped queries and arbitrary
    /// `select_raw` projections where the record schema does not apply.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) when the request fails or RDW answers with a non-success status.
    pub async fn get_projection(&self) -> Result<Vec<Row>> {
        self.fetch_rows(&self.to_soql_params()?).await
    }

    /// Pages through the full result set lazily.
    ///
    /// An outer `limit` or `offset` on the builder is respected as the bounds
    /// of the window, while each request pulls `page_size` rows from RDW.
    ///
    /// ```no_run
    /// use rdw_opendata::Rdw;
    /// use rdw_opendata::fields::RegisteredVehicleField;
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<(), rdw_opendata::Error> {
    /// let rdw = Rdw::new();
    /// let mut vehicles = rdw
    ///     .registered_vehicles()
    ///     .where_eq(RegisteredVehicleField::Brand, "VOLKSWAGEN")
    ///     .iterate(1000);
    /// while let Some(vehicle) = vehicles.next().await {
    ///     let vehicle = vehicle?;
    ///     println!("{:?}", vehicle.license_plate);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn iterate(&self, page_size: u64) -> RecordIter<R> {
        let state = if page_size == 0 {
            Err(Self::invalid("pageSize must be > 0."))
        } else {
            self.to_soql_params().map(|mut base| {
                base.remove("$limit");
                base.remove("$offset");
                base
            })
        };
        let (base, pending_error) = match state {
            Ok(base) => (base, None),
            Err(error) => (SoqlParams::new(), Some(error)),
        };
        RecordIter {
            client: Arc::clone(&self.client),
            base,
            pending_error,
            page_size,
            start_offset: self.offset.unwrap_or(0),
            hard_limit: self.limit,
            emitted: 0,
            buffer: VecDeque::new(),
            finished: false,
            record: PhantomData,
        }
    }
}

/// Lazily pages through a result set. Created by [`QueryBuilder::iterate`].
pub struct RecordIter<R: Record> {
    client: Arc<SocrataClient>,
    base: SoqlParams,
    pending_error: Option<Error>,
    page_size: u64,
    start_offset: u64,
    hard_limit: Option<u64>,
    emitted: u64,
    buffer: VecDeque<R>,
    finished: bool,
    record: PhantomData<fn() -> R>,
}

impl<R: Record> fmt::Debug for RecordIter<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecordIter")
            .field("dataset", &R::schema().dataset_id)
            .field("page_size", &self.page_size)
            .field("emitted", &self.emitted)
            .field("finished", &self.finished)
            .finish_non_exhaustive()
    }
}

impl<R: Record> RecordIter<R> {
    /// The next record, fetching another page when the buffered one is exhausted.
    ///
    /// Yields `Some(Err(..))` once when a request fails, then `None`.
    pub async fn next(&mut self) -> Option<Result<R>> {
        loop {
            if let Some(record) = self.buffer.pop_front() {
                return Some(Ok(record));
            }
            if self.finished {
                return None;
            }
            if let Some(error) = self.pending_error.take() {
                self.finished = true;
                return Some(Err(error));
            }
            let remaining = self
                .hard_limit
                .map(|limit| limit.saturating_sub(self.emitted));
            if remaining == Some(0) {
                self.finished = true;
                return None;
            }
            let request_size =
                remaining.map_or(self.page_size, |remaining| remaining.min(self.page_size));
            let mut params = self.base.clone();
            params.insert("$limit", request_size.to_string());
            params.insert("$offset", (self.start_offset + self.emitted).to_string());
            let rows = match self
                .client
                .get_rows(R::schema().dataset_id.as_str(), &params)
                .await
            {
                Ok(rows) => rows,
                Err(error) => {
                    self.finished = true;
                    return Some(Err(error));
                }
            };
            if rows.is_empty() {
                self.finished = true;
                return None;
            }
            self.emitted += rows.len() as u64;
            if (rows.len() as u64) < request_size {
                self.finished = true;
            }
            self.buffer.extend(rows.iter().map(R::from_row));
        }
    }

    /// Drains the iterator into a vector, stopping at the first error.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) when the request fails or RDW answers with a non-success status.
    pub async fn try_collect(mut self) -> Result<Vec<R>> {
        let mut records = Vec::new();
        while let Some(record) = self.next().await {
            records.push(record?);
        }
        Ok(records)
    }
}
