# Changelog

All notable changes to `rdw-opendata` will be documented in this file.

## Unreleased

### Added

- Initial Rust port of [nieknijland/rdw-opendata-php](https://github.com/NiekNijland/rdw-opendata-php) v0.5.0: typed records and field enums for the ten RDW `Voertuigen` datasets, an immutable generic SoQL `QueryBuilder`, `Relations`, typed `Error` including `RateLimit { retry_after }`, schema introspection, an `HttpTransport` seam with a reqwest default, and `FakeRdw` behind the `testing` feature.
- `cargo xtask generate [--check]` code generator that renders `src/fields` and `src/records` from `schema/*.json` and `metadata/*.json`.
