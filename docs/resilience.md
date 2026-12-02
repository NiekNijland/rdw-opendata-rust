---
title: Resilience
weight: 13
---

## Options

Every request goes through one transport that applies the same resilience options as the other client packages in this family. Set them on `Configuration` (the PHP package uses camelCase names for the same options).

```rust
use rdw_opendata::{Configuration, Rdw};

# fn run() -> Result<(), rdw_opendata::Error> {
let configuration = Configuration::default()
    .with_max_retries(2)
    .with_retry_delay_milliseconds(200)
    .with_request_delay_milliseconds(500)
    .with_request_delay_jitter_milliseconds(250)
    .with_max_requests_per_window(100);
configuration.validate()?;
let rdw = Rdw::with_configuration(configuration);
# let _ = rdw;
# Ok(())
# }
```

| Option | Default | Meaning |
| --- | --- | --- |
| `timeout` | `10s` | Request timeout (the shared `request_timeout_seconds` option), must be greater than 0. |
| `max_retries` | `0` | Retries on transport errors and HTTP `403`, `429` and `5xx`. `0` means a single attempt. |
| `retry_delay_milliseconds` | `200` | Base backoff, doubled per attempt with 25% jitter. `0` disables the backoff. |
| `default_headers` | empty | Headers merged over `Accept`, `User-Agent` and `X-App-Token`. |
| clock (`SocrataClient::with_clock`) | Tokio clock | `Clock` trait with `sleep_milliseconds()` and `now()`. Use `testing::FakeClock` in tests. |
| `request_delay_milliseconds` | `0` | Delay between operations, never before the first one. |
| `request_delay_jitter_milliseconds` | `0` | Random extra delay (0 to this value) added to the request delay. |
| `max_requests_per_window` | `0` | Requests allowed before `reset_stats()` must be called. `0` means unlimited. |
| `proxy_url` | `None` | Proxy for the default transport: `http://`, `https://` or `socks5://`. |

Invalid values make `Configuration::validate()` and `SocrataClient::try_new()` return `Error::Client`. `SocrataClient::new()` and `Rdw::with_configuration()` report the same error from the first request.

## Behaviour

- Retries use exponential backoff: `retry_delay_milliseconds * 2^(attempt - 1)` with 25% jitter, never negative. A `403` also clears the session cookies before the retry.
- On `429` and `503` a `Retry-After` header (seconds or HTTP date) is honoured when it is larger than the computed backoff, capped at 60 seconds.
- Redirects (`301`, `302`, `303`, `307`, `308`) are followed by the client up to 5 times, the retry counter restarts per hop. A missing `Location` header or more than 5 redirects returns `Error::Client`. Custom transports must not follow redirects themselves.
- Cookies from `Set-Cookie` are replayed on later requests, an empty value deletes the cookie, `reset_session()` clears them.
- Status mapping: `200` is a success, `204` returns an empty result, `410` returns `Error::Gone`, `404` returns `Error::NotFound`, `429` returns `Error::RateLimit` only once the retries are exhausted (with `retry_after`), anything else returns `Error::Http`.
- Exceeding `max_requests_per_window` returns an `Error::Client` telling you to call `reset_stats()`.
- Malformed JSON stays `Error::InvalidResponse`.

## Stats

`stats()` (on `Rdw` and `SocrataClient`) returns `requests`, `successes`, `failures` (transport errors and HTTP `5xx`), `content_failures` (other HTTP `4xx`), `retries`, `session_resets`, `last_request_at` (unix seconds or `None`) and `total_sleep_ms`. `reset_stats()` resets them.
