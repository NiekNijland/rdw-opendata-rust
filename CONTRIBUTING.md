# Contributing

Contributions are welcome through pull requests.

Run `scripts/check.sh` before opening a pull request. It runs formatting, clippy with `-D warnings`, nextest, doctests, rustdoc, `cargo xtask generate --check`, cargo-deny, cargo-machete and typos; set `FULL=1` to add the 85% line-coverage gate. See [docs/testing.md](docs/testing.md) for the testing guide. Include a regression test for a bug fix and update the Markdown examples when changing the public API. Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/). Public types should implement `Debug`; fallible operations should return typed errors rather than panic on expected failures.

The field enums in `src/fields/` and the records in `src/records/` are generated. Change `schema/*.json` and run `cargo xtask generate`, never edit them by hand. See [docs/schema-regeneration.md](docs/schema-regeneration.md).

Keep Cargo.lock committed, including for this library, to make CI and advisory checks reproducible.
