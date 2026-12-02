---
title: Schema regeneration
weight: 10
---

Field enums and records live in `src/fields/` and `src/records/` and are generated. Never edit them by hand.

They are produced by the `xtask` generator from two inputs:

- `schema/<dataset-id>.json`: the curated overrides. One file per dataset, listing every RDW field with its English variant name, snake_case property, cast type and optional vocabulary. This is the canonical source of truth.
- `metadata/<dataset-id>.json`: the checked-in metadata snapshot RDW publishes for the dataset.

```sh
cargo xtask generate           # regenerate src/fields and src/records
cargo xtask generate --check   # fail if regeneration would change files (CI)
```

Generation fails loudly when an RDW metadata field has no override or when an override points at a field RDW no longer exposes. That is the stability contract: the typed surface cannot silently lose fields.

```text
Schema drift for dataset "jqs4-4kvw":
  - fields present in RDW metadata but not in overrides: brand_new_rdw_field
```

## Adding a dataset

1. Add the `DatasetId` variant, its Socrata id and public name in `src/datasets.rs`.
2. Drop the RDW metadata JSON into `metadata/<id>.json`.
3. Write `schema/<id>.json` with one entry per RDW field. Every field must be mapped, even if its cast is `excluded`.
4. Run `cargo xtask generate` and commit the produced files.
5. Add the dataset to `SchemaRegistry::get` and a typed accessor on `Rdw`.
6. Add the dataset to the table in [usage](usage.md).

## Override file format

```json
{
  "dataset_id": "jqs4-4kvw",
  "dataset_variant": "OdometerJudgementExplanations",
  "record": "OdometerJudgementExplanation",
  "fields": [
    {
      "key": "code_toelichting_tellerstandoordeel",
      "variant": "OdometerJudgementCode",
      "property": "odometer_judgement_code",
      "cast": "string"
    }
  ]
}
```

`cast` is one of `string`, `integer`, `decimal`, `boolean`, `calendar_date`, `numeric_date` or `excluded`. A field may carry `"vocabulary": {"exhaustive": true, "values": ["..."]}`.
