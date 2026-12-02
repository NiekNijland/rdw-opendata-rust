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

pub fn field_enum(dataset: &DatasetOverrides) -> String {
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
    let _ = writeln!(out, "impl Field for {name} {{");
    let _ = writeln!(out, "    fn rdw_key(self) -> &'static str {{");
    let _ = writeln!(out, "        match self {{");
    for field in &exposed {
        let _ = writeln!(
            out,
            "            Self::{} => {},",
            field.variant,
            quote(&field.key)
        );
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    fn name(self) -> &'static str {{");
    let _ = writeln!(out, "        match self {{");
    for field in &exposed {
        let _ = writeln!(
            out,
            "            Self::{} => {},",
            field.variant,
            quote(&field.variant)
        );
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    fn cast_type(self) -> CastType {{");
    let _ = writeln!(out, "        match self {{");
    for field in &exposed {
        let _ = writeln!(
            out,
            "            Self::{} => CastType::{},",
            field.variant,
            field.cast.variant()
        );
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "}}");
    out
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

pub fn record(dataset: &DatasetOverrides) -> String {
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
    let _ = writeln!(out, "#[derive(Debug, Clone, PartialEq, Default)]");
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
    let _ = writeln!(out, "impl Record for {name} {{");
    let _ = writeln!(out, "    type Field = {field_enum};");
    let _ = writeln!(out);
    let _ = writeln!(out, "    fn schema() -> &'static DatasetSchema {{");
    let _ = writeln!(out, "        &SCHEMA");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out);
    let _ = writeln!(out, "    fn from_row(row: &Row) -> Self {{");
    let _ = writeln!(out, "        Self {{");
    for field in &exposed {
        let _ = writeln!(
            out,
            "            {}: {},",
            property_identifier(&field.property),
            from_row_expression(field)
        );
    }
    let _ = writeln!(out, "        }}");
    let _ = writeln!(out, "    }}");
    let _ = writeln!(out, "}}");
    out
}

pub fn fields_mod(datasets: &[DatasetOverrides]) -> String {
    module_index(
        datasets,
        "Generated field enums, one per dataset.",
        |dataset| dataset.field_enum_name(),
    )
}

pub fn records_mod(datasets: &[DatasetOverrides]) -> String {
    module_index(
        datasets,
        "Generated typed records, one per dataset.",
        |dataset| dataset.record.clone(),
    )
}

fn module_index(
    datasets: &[DatasetOverrides],
    summary: &str,
    exported: impl Fn(&DatasetOverrides) -> String,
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
