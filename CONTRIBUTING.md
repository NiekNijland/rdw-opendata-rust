# Contributing

Contributions are welcome through pull requests.

For Rust changes, run the commands in [docs/testing.md](docs/testing.md). Include a regression test for a bug fix and update the Markdown examples when changing the public API. Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/). Public types should implement `Debug`; fallible operations should return typed errors rather than panic on expected failures.

The field enums in `src/fields/` and the records in `src/records/` are generated. Change `schema/*.json` and run `cargo xtask generate`, never edit them by hand. See [docs/schema-regeneration.md](docs/schema-regeneration.md).

Keep Cargo.lock committed, including for this library, to make CI and advisory checks reproducible.
