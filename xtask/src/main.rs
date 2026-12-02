//! `cargo xtask generate [--check]` regenerates `src/fields` and `src/records`.
#![expect(
    clippy::expect_used,
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "dev CLI"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use xtask::{Generator, write_files};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives inside the workspace root")
        .to_path_buf()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("generate") {
        eprintln!("Usage: cargo xtask generate [--check]");
        return ExitCode::FAILURE;
    }
    let check = args.iter().skip(1).any(|argument| argument == "--check");
    let root = root();
    let generator = Generator::new(root.join("schema"), root.join("metadata"));
    let files = match generator.generate() {
        Ok(files) => files,
        Err(error) => {
            eprintln!("Generation failed: {error}");
            return ExitCode::FAILURE;
        }
    };

    if check {
        let drift: Vec<&str> = files
            .iter()
            .filter(|file| {
                fs::read_to_string(root.join(&file.path)).unwrap_or_default() != file.contents
            })
            .map(|file| file.path.as_str())
            .collect();
        if !drift.is_empty() {
            eprintln!("Generated files are out of date. Re-run `cargo xtask generate`:");
            for path in drift {
                eprintln!("  - {path}");
            }
            return ExitCode::FAILURE;
        }
        println!(
            "OK: all {} generated files match metadata + schema overrides.",
            files.len()
        );
        return ExitCode::SUCCESS;
    }

    match write_files(&root, &files) {
        Ok(()) => {
            for file in &files {
                println!("wrote {}", file.path);
            }
            println!("Generated {} files.", files.len());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Failed to write generated files: {error}");
            ExitCode::FAILURE
        }
    }
}
