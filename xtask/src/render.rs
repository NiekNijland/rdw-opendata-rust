//! Renders the generated Rust source for fields and records.

use std::fmt::Write;

use crate::overrides::{DatasetOverrides, FieldOverride};

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "box", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "static", "struct", "super", "trait", "true", "type", "unsafe",
    "use", "where", "while",
];

fn property_identifier(property: &str) -> String {
    if KEYWORDS.contains(&property) {
        format!("r#{property}")
    } else {
        property.to_owned()
    }
}

fn quote(value: &str) -> String {
    format!("{value:?}")
}

fn banner(dataset: &DatasetOverrides) -> String {
    format!(
        "GENERATED FILE, do not edit by hand. Update `schema/{}.json` and re-run\n//! `cargo xtask generate`.",
        dataset.dataset_id
    )
}

/// Renders `src/fields/<dataset>.rs`.
#[must_use]
pub(crate) fn field_enum(dataset: &DatasetOverrides) -> String {
    let name = dataset.field_enum_name();
    let exposed: Vec<&FieldOverride> = dataset.exposed_fields().collect();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "//! Public-facing field names for RDW dataset `{}`.",
        dataset.dataset_id
    );
    let _ = writeln!(out, "//!");
    let _ = writeln!(out, "//! {}", banner(dataset));
    let _ = writeln!(out);
    let _ = writeln!(out, "use crate::data::Field;");
    let _ = writeln!(out, "use crate::schema::CastType;");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "/// Typed field names for RDW dataset `{}`.",
        dataset.dataset_id
    );
    let _ = writeln!(
        out,
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]"
    );
    let _ = writeln!(out, "pub enum {name} {{");
    for field in &exposed {
        let _ = writeln!(out, "    /// RDW field `{}`.", field.key);
        let _ = writeln!(out, "    {},", field.variant);
    }
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
    let _ = writeln!(out, "impl {name} {{");
    let _ = writeln!(
        out,
        "    /// Every exposed field of the dataset, in schema order."
    );
    let _ = writeln!(out, "    pub const ALL: &'static [Self] = &[");
    for field in &exposed {
        let _ = writeln!(out, "        Self::{},", field.variant);
    }
    let _ = writeln!(out, "    ];");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
    write_field_impl(&mut out, &name, &exposed);
    out
}

const MAX_FUNCTION_LINES: usize = 80;
const MAX_LINE_WIDTH: usize = 100;

fn write_method(out: &mut String, signature: &str, opener: &str, body: &[String]) {
    let lines: usize = body.iter().map(|line| line.lines().count()).sum();
    if lines + 4 > MAX_FUNCTION_LINES {
        let _ = writeln!(
            out,
            "    #[expect(clippy::too_many_lines, reason = \"generated exhaustive table\")]"
        );
    }
    let _ = writeln!(out, "    {signature} {{");
    let _ = writeln!(out, "        {opener} {{");
    for line in body {
        let _ = writeln!(out, "{line}");
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "    }}");
}

fn match_arm(field: &FieldOverride, value: &str) -> String {
    format!("            Self::{} => {value},", field.variant)
}

fn grouped_cast_arms(exposed: &[&FieldOverride]) -> Vec<String> {
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for field in exposed {
        let cast = field.cast.variant();
        match groups.iter_mut().find(|(existing, _)| *existing == cast) {
            Some((_, variants)) => variants.push(&field.variant),
            None => groups.push((cast, vec![&field.variant])),
        }
    }
    groups
        .into_iter()
        .map(|(cast, variants)| {
            let patterns: Vec<String> = variants
                .iter()
                .map(|variant| format!("Self::{variant}"))
                .collect();
            let single = format!("            {} => CastType::{cast},", patterns.join(" | "));
            if single.len() <= MAX_LINE_WIDTH {
                return single;
            }
            format!(
                "            {} => CastType::{cast},",
                patterns.join("\n            | ")
            )
        })
        .collect()
}

fn write_field_impl(out: &mut String, name: &str, exposed: &[&FieldOverride]) {
    let _ = writeln!(out, "impl Field for {name} {{");
    let keys: Vec<String> = exposed
        .iter()
        .map(|field| match_arm(field, &quote(&field.key)))
        .collect();
    write_method(out, "fn rdw_key(self) -> &'static str", "match self", &keys);
    let _ = writeln!(out);
    let names: Vec<String> = exposed
        .iter()
        .map(|field| match_arm(field, &quote(&field.variant)))
        .collect();
    write_method(out, "fn name(self) -> &'static str", "match self", &names);
    let _ = writeln!(out);
    write_method(
        out,
        "fn cast_type(self) -> CastType",
        "match self",
        &grouped_cast_arms(exposed),
    );
    let _ = writeln!(out, "}}");
}

fn from_row_expression(field: &FieldOverride) -> String {
    use crate::overrides::CastType::{
        Boolean, CalendarDate, Decimal, Excluded, Integer, NumericDate, String,
    };
    let function = match field.cast {
        String | Decimal | Excluded => "to_string",
        Integer => "to_integer",
        Boolean => "to_boolean",
        CalendarDate => "to_calendar_date",
        NumericDate => "to_numeric_date",
    };
    format!("cast::{function}(row.get({}))", quote(&field.key))
}

/// Renders `src/records/<dataset>.rs`.
#[must_use]
pub(crate) fn record(dataset: &DatasetOverrides) -> String {
    let name = &dataset.record;
    let field_enum = dataset.field_enum_name();
    let exposed: Vec<&FieldOverride> = dataset.exposed_fields().collect();
    let uses_dates = exposed.iter().any(|field| field.cast.is_date());
    let mut out = String::new();
    let _ = writeln!(
        out,
        "//! Typed record for RDW dataset `{}`.",
        dataset.dataset_id
    );
    let _ = writeln!(out, "//!");
    let _ = writeln!(out, "//! {}", banner(dataset));
    let _ = writeln!(out);
    if uses_dates {
        let _ = writeln!(out, "use chrono::{{DateTime, Utc}};");
        let _ = writeln!(out);
    }
    let _ = writeln!(out, "use crate::data::{{Record, Row, cast}};");
    let _ = writeln!(out, "use crate::datasets::DatasetId;");
    let _ = writeln!(out, "use crate::fields::{field_enum};");
    if dataset
        .fields
        .iter()
        .any(|field| field.vocabulary.is_some())
    {
        let _ = writeln!(
            out,
            "use crate::schema::{{CastType, DatasetSchema, FieldDescriptor, ValueVocabulary}};"
        );
    } else {
        let _ = writeln!(
            out,
            "use crate::schema::{{CastType, DatasetSchema, FieldDescriptor}};"
        );
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "/// Typed record for RDW dataset `{}`.",
        dataset.dataset_id
    );
    let _ = writeln!(out, "#[derive(Debug, Clone, PartialEq, Eq, Default)]");
    let _ = writeln!(out, "pub struct {name} {{");
    for field in &exposed {
        let _ = writeln!(out, "    /// RDW field `{}`.", field.key);
        let _ = writeln!(
            out,
            "    pub {}: {},",
            property_identifier(&field.property),
            field.cast.rust_type()
        );
    }
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
    write_schema_static(&mut out, dataset);
    write_record_impl(&mut out, name, &field_enum, &exposed);
    out
}

fn write_schema_static(out: &mut String, dataset: &DatasetOverrides) {
    let name = &dataset.record;
    let _ = writeln!(out, "static SCHEMA: DatasetSchema = DatasetSchema {{");
    let _ = writeln!(
        out,
        "    dataset_id: DatasetId::{},",
        dataset.dataset_variant
    );
    let _ = writeln!(out, "    record: {},", quote(name));
    let _ = writeln!(out, "    fields: &[");
    for field in &dataset.fields {
        let _ = writeln!(out, "        FieldDescriptor {{");
        let _ = writeln!(out, "            rdw_key: {},", quote(&field.key));
        let _ = writeln!(out, "            variant: {},", quote(&field.variant));
        let _ = writeln!(out, "            property: {},", quote(&field.property));
        let _ = writeln!(out, "            cast: CastType::{},", field.cast.variant());
        match &field.vocabulary {
            None => {
                let _ = writeln!(out, "            vocabulary: None,");
            }
            Some(vocabulary) => {
                let constructor = if vocabulary.exhaustive {
                    "closed"
                } else {
                    "examples"
                };
                let _ = writeln!(
                    out,
                    "            vocabulary: Some(ValueVocabulary::{constructor}(&["
                );
                for value in &vocabulary.values {
                    let _ = writeln!(out, "                {},", quote(value));
                }
                let _ = writeln!(out, "            ])),");
            }
        }
        let _ = writeln!(out, "        }},");
    }
    let _ = writeln!(out, "    ],");
    let _ = writeln!(out, "}};");
    let _ = writeln!(out);
}

fn write_record_impl(out: &mut String, name: &str, field_enum: &str, exposed: &[&FieldOverride]) {
    let _ = writeln!(out, "impl Record for {name} {{");
    let _ = writeln!(out, "    type Field = {field_enum};");
    let _ = writeln!(out);
    let _ = writeln!(out, "    fn schema() -> &'static DatasetSchema {{");
    let _ = writeln!(out, "        &SCHEMA");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let assignments: Vec<String> = exposed
        .iter()
        .map(|field| {
            format!(
                "            {}: {},",
                property_identifier(&field.property),
                from_row_expression(field)
            )
        })
        .collect();
    write_method(out, "fn from_row(row: &Row) -> Self", "Self", &assignments);
    let _ = writeln!(out, "}}");
}

/// Renders `src/fields/mod.rs`.
#[must_use]
pub(crate) fn fields_mod(datasets: &[DatasetOverrides]) -> String {
    module_index(
        datasets,
        "Generated field enums, one per dataset.",
        DatasetOverrides::field_enum_name,
    )
}

/// Renders `src/records/mod.rs`.
#[must_use]
pub(crate) fn records_mod(datasets: &[DatasetOverrides]) -> String {
    module_index(
        datasets,
        "Generated typed records, one per dataset.",
        |dataset| dataset.record.clone(),
    )
}

fn module_index<S: Fn(&DatasetOverrides) -> String>(
    datasets: &[DatasetOverrides],
    summary: &str,
    exported: S,
) -> String {
    let mut sorted: Vec<&DatasetOverrides> = datasets.iter().collect();
    sorted.sort_by_key(|dataset| dataset.module_name());
    let mut out = String::new();
    let _ = writeln!(out, "//! {summary}");
    let _ = writeln!(out, "//!");
    let _ = writeln!(
        out,
        "//! GENERATED FILE, do not edit by hand. Re-run `cargo xtask generate`."
    );
    let _ = writeln!(out);
    for dataset in &sorted {
        let _ = writeln!(out, "mod {};", dataset.module_name());
    }
    let _ = writeln!(out);
    for dataset in &sorted {
        let _ = writeln!(
            out,
            "pub use {}::{};",
            dataset.module_name(),
            exported(dataset)
        );
    }
    out
}
