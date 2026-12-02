//! Makes every Markdown guide available to rustdoc's doctest runner.

use std::fmt::Write as _;
use std::io::Write as _;
use std::{env, fs, io, path::Path};

fn collect_pages(directory: &Path, pages: &mut Vec<std::path::PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_pages(&path, pages)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    writeln!(io::stdout(), "cargo:rerun-if-changed=docs")?;
    let mut pages = Vec::new();
    collect_pages(Path::new("docs"), &mut pages)?;
    pages.sort();

    let mut tests = String::new();
    for (index, path) in pages.iter().enumerate() {
        let path = fs::canonicalize(path)?;
        let path = path.to_str().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Documentation paths must be UTF-8",
            )
        })?;
        writeln!(
            tests,
            "#[doc = include_str!({path:?})]\nmod page_{index} {{}}"
        )
        .map_err(io::Error::other)?;
    }
    let out_dir = env::var_os("OUT_DIR")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Cargo did not set OUT_DIR"))?;
    fs::write(Path::new(&out_dir).join("documentation.rs"), tests)
}
