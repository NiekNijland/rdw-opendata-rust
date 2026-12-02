//! Port of `EnumGeneratorTest`, `SchemaSnapshotTest` and `CoverageTest`.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;
use xtask::{GeneratedFile, Generator, GeneratorError, SchemaSnapshot};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

struct TempDirectory(PathBuf);

impl TempDirectory {
    fn new(label: &str) -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "rdw-{label}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn with_real_metadata() -> Self {
        let directory = Self::new("generator");
        for entry in fs::read_dir(root().join("metadata")).unwrap() {
            let path = entry.unwrap().path();
            fs::copy(&path, directory.0.join(path.file_name().unwrap())).unwrap();
        }
        directory
    }

    fn write(&self, dataset_id: &str, contents: &str) {
        fs::write(self.0.join(format!("{dataset_id}.json")), contents).unwrap();
    }
}

impl Drop for TempDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn find<'a>(files: &'a [GeneratedFile], path: &str) -> &'a str {
    &files
        .iter()
        .find(|file| file.path == path)
        .unwrap_or_else(|| panic!("Generator did not emit {path}"))
        .contents
}

fn generate_with(metadata: &TempDirectory) -> Result<Vec<GeneratedFile>, GeneratorError> {
    Generator::new(root().join("schema"), &metadata.0).generate()
}

#[test]
fn renders_an_enum_file_for_each_dataset() {
    let metadata = TempDirectory::with_real_metadata();

    let files = generate_with(&metadata).unwrap();

    let enum_file = find(&files, "src/fields/odometer_judgement_explanation.rs");
    assert!(enum_file.contains("pub enum OdometerJudgementExplanationField {"));
    assert!(enum_file.contains(
        "    /// RDW field `code_toelichting_tellerstandoordeel`.\n    OdometerJudgementCode,"
    ));
    assert!(
        enum_file
            .contains("Self::OdometerJudgementCode => \"code_toelichting_tellerstandoordeel\",")
    );
    assert!(enum_file.contains("GENERATED FILE"));
}

#[test]
fn renders_a_record_file_with_the_chrono_import_only_when_needed() {
    let metadata = TempDirectory::with_real_metadata();

    let files = generate_with(&metadata).unwrap();

    let odometer = find(&files, "src/records/odometer_judgement_explanation.rs");
    assert!(!odometer.contains("use chrono::"));
    assert!(odometer.contains("pub odometer_judgement_code: Option<String>,"));
    let vehicle = find(&files, "src/records/registered_vehicle.rs");
    assert!(vehicle.contains("use chrono::{DateTime, Utc};"));
    assert!(vehicle.contains("pub apk_expiry_date: Option<DateTime<Utc>>,"));
    assert!(vehicle.contains("pub r#type: Option<String>,"));
}

#[test]
fn excluded_fields_do_not_appear_in_the_generated_enum_or_record() {
    let metadata = TempDirectory::with_real_metadata();

    let files = generate_with(&metadata).unwrap();

    let enum_file = find(&files, "src/fields/registered_vehicle.rs");
    let record = find(&files, "src/records/registered_vehicle.rs");
    assert!(!enum_file.contains("\"datum_tenaamstelling\""));
    assert!(!record.contains("apk_expiry_date_legacy:"));
    assert!(!record.contains("axles_api_url:"));
    assert!(
        record.contains("variant: \"AxlesApiUrl\""),
        "excluded fields stay in the schema"
    );
}

#[test]
fn emits_module_indexes() {
    let metadata = TempDirectory::with_real_metadata();

    let files = generate_with(&metadata).unwrap();

    assert!(
        find(&files, "src/fields/mod.rs")
            .contains("pub use registered_vehicle::RegisteredVehicleField;")
    );
    assert!(
        find(&files, "src/records/mod.rs")
            .contains("pub use registered_vehicle::RegisteredVehicle;")
    );
    assert_eq!(files.len(), 22);
}

#[test]
fn fails_when_metadata_has_a_field_not_present_in_overrides() {
    let metadata = TempDirectory::with_real_metadata();
    metadata.write(
        "jqs4-4kvw",
        &json!({"columns": [
            {"fieldName": "code_toelichting_tellerstandoordeel"},
            {"fieldName": "toelichting_tellerstandoordeel"},
            {"fieldName": "brand_new_rdw_field"},
        ]})
        .to_string(),
    );

    let error = generate_with(&metadata).unwrap_err();

    let message = error.to_string();
    assert!(matches!(error, GeneratorError::SchemaDrift { .. }));
    assert!(message.contains("jqs4-4kvw"));
    assert!(message.contains("brand_new_rdw_field"));
    assert!(message.contains("not in overrides"));
}

#[test]
fn fails_when_overrides_reference_a_field_no_longer_in_metadata() {
    let metadata = TempDirectory::with_real_metadata();
    metadata.write(
        "jqs4-4kvw",
        &json!({"columns": [{"fieldName": "code_toelichting_tellerstandoordeel"}]}).to_string(),
    );

    let error = generate_with(&metadata).unwrap_err();

    let message = error.to_string();
    assert!(message.contains("toelichting_tellerstandoordeel"));
    assert!(message.contains("not in RDW metadata"));
}

#[test]
fn snapshot_returns_non_internal_field_keys() {
    let directory = TempDirectory::new("snapshot");
    directory.write(
        "jqs4-4kvw",
        &json!({"columns": [
            {"fieldName": ":id", "name": "internal", "dataTypeName": "meta_data"},
            {"fieldName": "code_toelichting_tellerstandoordeel", "name": "Code", "dataTypeName": "text"},
            {"fieldName": "toelichting_tellerstandoordeel", "name": "Desc", "dataTypeName": "text"},
        ]})
        .to_string(),
    );

    let keys = SchemaSnapshot::new(&directory.0)
        .field_keys_for("jqs4-4kvw")
        .unwrap();

    assert_eq!(
        keys,
        [
            "code_toelichting_tellerstandoordeel",
            "toelichting_tellerstandoordeel"
        ]
    );
}

#[test]
fn snapshot_fails_when_the_file_is_missing() {
    let directory = TempDirectory::new("snapshot");

    let error = SchemaSnapshot::new(&directory.0)
        .field_keys_for("jqs4-4kvw")
        .unwrap_err();

    assert!(matches!(error, GeneratorError::SnapshotNotFound(_)));
    assert!(error.to_string().contains("not found"));
}

#[test]
fn snapshot_fails_on_invalid_json() {
    let directory = TempDirectory::new("snapshot");
    directory.write("jqs4-4kvw", "{not-json");

    let error = SchemaSnapshot::new(&directory.0)
        .field_keys_for("jqs4-4kvw")
        .unwrap_err();

    assert!(error.to_string().contains("Invalid metadata snapshot"));
}

#[test]
fn snapshot_fails_when_the_columns_key_is_missing() {
    let directory = TempDirectory::new("snapshot");
    directory.write("jqs4-4kvw", &json!({"name": "nope"}).to_string());

    let error = SchemaSnapshot::new(&directory.0)
        .field_keys_for("jqs4-4kvw")
        .unwrap_err();

    assert!(error.to_string().contains("Invalid metadata snapshot"));
}

#[test]
fn every_metadata_field_is_covered_by_overrides() {
    let files = Generator::new(root().join("schema"), root().join("metadata"))
        .generate()
        .unwrap();

    assert!(!files.is_empty(), "Generator returned no files.");
}

#[test]
fn committed_generated_files_are_up_to_date() {
    let files = Generator::new(root().join("schema"), root().join("metadata"))
        .generate()
        .unwrap();

    let drift: Vec<&str> = files
        .iter()
        .filter(|file| {
            fs::read_to_string(root().join(&file.path)).unwrap_or_default() != file.contents
        })
        .map(|file| file.path.as_str())
        .collect();

    assert!(drift.is_empty(), "run `cargo xtask generate`: {drift:?}");
}

#[test]
fn duplicate_keys_in_overrides_are_rejected() {
    let directory = TempDirectory::new("overrides");
    fs::write(
        directory.0.join("jqs4-4kvw.json"),
        json!({
            "dataset_id": "jqs4-4kvw",
            "dataset_variant": "OdometerJudgementExplanations",
            "record": "OdometerJudgementExplanation",
            "fields": [
                {"key": "a", "variant": "A", "property": "a", "cast": "string"},
                {"key": "a", "variant": "B", "property": "b", "cast": "string"},
            ],
        })
        .to_string(),
    )
    .unwrap();

    let error = Generator::new(&directory.0, root().join("metadata"))
        .generate()
        .unwrap_err();

    assert!(matches!(error, GeneratorError::InvalidOverrides(..)));
    assert!(error.to_string().contains("duplicate key \"a\""));
}
