# Changelog

All notable changes to `rdw-opendata` will be documented in this file.

## Unreleased

### Added

- Shared resilience transport: `Configuration` options `max_retries`, `retry_delay_milliseconds`, `default_headers`, `request_delay_milliseconds`, `request_delay_jitter_milliseconds`, `max_requests_per_window` and `proxy_url`, a `Clock` trait with `TokioClock` and `testing::FakeClock`, exponential backoff with jitter, `Retry-After` handling, client-side redirects, session cookies, `Stats` via `stats()` / `reset_stats()` / `reset_session()`, `Configuration::validate()` and `SocrataClient::try_new()`. New errors `Error::NotFound`, `Error::Gone` and `Error::Client`. HTTP 429 is retried first and surfaces as `Error::RateLimit` only when retries are exhausted. Defaults keep a single attempt.
- Initial Rust port of [nieknijland/rdw-opendata-php](https://github.com/NiekNijland/rdw-opendata-php) v0.5.0: typed records and field enums for the ten RDW `Voertuigen` datasets, an immutable generic SoQL `QueryBuilder`, `Relations`, typed `Error` including `RateLimit { retry_after }`, schema introspection, an `HttpTransport` seam with a reqwest default, and `FakeRdw` behind the `testing` feature.
- `cargo xtask generate [--check]` code generator that renders `src/fields` and `src/records` from `schema/*.json` and `metadata/*.json`.
