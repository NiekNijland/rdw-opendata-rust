//! Tests for the shared resilience transport: retries, backoff, delays, window, redirects, cookies and stats.
#![cfg(test)]

pub mod common;

use std::sync::Arc;
use std::time::Duration;

use common::SpyTransport;
use rdw_opendata::testing::FakeClock;
use rdw_opendata::{Configuration, Error, HttpResponse, SocrataClient, SoqlParams};

fn empty() -> HttpResponse {
    HttpResponse::new(200, "[]")
}

fn build(
    results: Vec<Result<HttpResponse, Error>>,
    configuration: Configuration,
) -> (SocrataClient, Arc<SpyTransport>, Arc<FakeClock>) {
    let transport = SpyTransport::from_results(results);
    let clock = Arc::new(FakeClock::new());
    let client =
        SocrataClient::with_transport(configuration, Arc::<SpyTransport>::clone(&transport))
            .with_clock(Arc::<FakeClock>::clone(&clock));
    (client, transport, clock)
}

fn responses(
    list: Vec<HttpResponse>,
    configuration: Configuration,
) -> (SocrataClient, Arc<SpyTransport>, Arc<FakeClock>) {
    build(list.into_iter().map(Ok).collect(), configuration)
}

async fn fetch(client: &SocrataClient) -> Result<usize, Error> {
    client
        .get_rows("abcd-1234", &SoqlParams::new())
        .await
        .map(|rows| rows.len())
}

#[tokio::test]
async fn defaults_make_a_single_attempt() {
    let (client, transport, clock) = responses(
        vec![HttpResponse::new(500, "boom"), empty()],
        Configuration::default(),
    );

    let error = fetch(&client).await.unwrap_err();

    assert_eq!(
        error,
        Error::Http {
            status: 500,
            body: Some("boom".to_owned())
        }
    );
    assert_eq!(transport.count(), 1);
    assert_eq!(clock.sleep_calls(), Vec::<u64>::new());
}

#[tokio::test]
async fn retries_on_5xx_then_succeeds() {
    let (client, _, _) = responses(
        vec![
            HttpResponse::new(503, ""),
            HttpResponse::new(500, ""),
            empty(),
        ],
        Configuration::default().with_max_retries(2),
    );

    assert_eq!(fetch(&client).await.unwrap(), 0);

    let stats = client.stats();
    assert_eq!(stats.requests, 3);
    assert_eq!(stats.retries, 2);
    assert_eq!(stats.successes, 1);
}

#[tokio::test]
async fn retries_429_first_and_succeeds() {
    let (client, _, _) = responses(
        vec![HttpResponse::new(429, ""), empty()],
        Configuration::default().with_max_retries(1),
    );

    assert_eq!(fetch(&client).await.unwrap(), 0);
    assert_eq!(client.stats().retries, 1);
}

#[tokio::test]
async fn rate_limit_error_only_when_retries_are_exhausted() {
    let (client, transport, _) = responses(
        vec![
            HttpResponse::new(429, "a").with_header("Retry-After", "5"),
            HttpResponse::new(429, "b").with_header("Retry-After", "9"),
        ],
        Configuration::default().with_max_retries(1),
    );

    let error = fetch(&client).await.unwrap_err();

    assert!(error.is_rate_limit());
    assert_eq!(error.retry_after(), Some(Duration::from_secs(9)));
    assert_eq!(error.response_body(), Some("b"));
    assert_eq!(transport.count(), 2);
    assert_eq!(client.stats().content_failures, 1);
}

#[tokio::test]
async fn retries_on_transport_errors() {
    let (client, _, _) = build(
        vec![Err(Error::Transport("boom".to_owned())), Ok(empty())],
        Configuration::default().with_max_retries(1),
    );

    assert_eq!(fetch(&client).await.unwrap(), 0);
    assert_eq!(client.stats().retries, 1);
}

#[tokio::test]
async fn transport_error_after_retries_is_reported_with_status_zero() {
    let (client, _, _) = build(
        vec![Err(Error::Transport("boom".to_owned()))],
        Configuration::default(),
    );

    let error = fetch(&client).await.unwrap_err();

    assert_eq!(error, Error::Transport("boom".to_owned()));
    assert_eq!(error.status(), Some(0));
    assert_eq!(client.stats().failures, 1);
}

#[tokio::test]
async fn backoff_doubles_with_jitter_bounds() {
    let (client, _, clock) = responses(
        vec![
            HttpResponse::new(500, ""),
            HttpResponse::new(500, ""),
            HttpResponse::new(500, ""),
            empty(),
        ],
        Configuration::default()
            .with_max_retries(3)
            .with_retry_delay_milliseconds(1000),
    );

    fetch(&client).await.unwrap();

    let sleeps = clock.sleep_calls();
    assert_eq!(sleeps.len(), 3);
    for (sleep, base) in sleeps.iter().zip([1000_u64, 2000, 4000]) {
        assert!(
            *sleep >= base * 3 / 4 && *sleep <= base * 5 / 4,
            "{sleep} for {base}"
        );
    }
    assert!(
        (client.stats().total_sleep_ms
            - sleeps
                .iter()
                .map(|&sleep| f64::from(u32::try_from(sleep).unwrap()))
                .sum::<f64>())
        .abs()
            < f64::EPSILON
    );
}

#[tokio::test]
async fn zero_retry_delay_skips_the_backoff() {
    let (client, _, clock) = responses(
        vec![HttpResponse::new(500, ""), empty()],
        Configuration::default()
            .with_max_retries(1)
            .with_retry_delay_milliseconds(0),
    );

    fetch(&client).await.unwrap();

    assert_eq!(clock.sleep_calls(), Vec::<u64>::new());
}

#[tokio::test]
async fn retry_after_larger_than_backoff_is_honoured_and_capped() {
    let (client, _, clock) = responses(
        vec![
            HttpResponse::new(429, "").with_header("Retry-After", "10"),
            HttpResponse::new(503, "").with_header("Retry-After", "600"),
            empty(),
        ],
        Configuration::default()
            .with_max_retries(2)
            .with_retry_delay_milliseconds(100),
    );

    fetch(&client).await.unwrap();

    assert_eq!(clock.sleep_calls(), vec![10_000, 60_000]);
}

#[tokio::test]
async fn retry_after_smaller_than_backoff_is_ignored() {
    let (client, _, clock) = responses(
        vec![
            HttpResponse::new(429, "").with_header("Retry-After", "1"),
            empty(),
        ],
        Configuration::default()
            .with_max_retries(1)
            .with_retry_delay_milliseconds(10_000),
    );

    fetch(&client).await.unwrap();

    assert!(clock.sleep_calls()[0] >= 7500);
}

#[tokio::test]
async fn retry_after_http_date_is_resolved_against_the_clock() {
    let (client, _, clock) = responses(
        vec![
            HttpResponse::new(429, "").with_header("Retry-After", "Tue, 14 Nov 2023 22:14:00 GMT"),
            empty(),
        ],
        Configuration::default()
            .with_max_retries(1)
            .with_retry_delay_milliseconds(100),
    );
    clock.set_now(1_700_000_010.0);

    fetch(&client).await.unwrap();

    assert_eq!(clock.sleep_calls(), vec![30_000]);
}

#[tokio::test]
async fn retry_after_is_ignored_for_500() {
    let (client, _, clock) = responses(
        vec![
            HttpResponse::new(500, "").with_header("Retry-After", "30"),
            empty(),
        ],
        Configuration::default()
            .with_max_retries(1)
            .with_retry_delay_milliseconds(100),
    );

    fetch(&client).await.unwrap();

    assert!(clock.sleep_calls()[0] < 1000);
}

#[tokio::test]
async fn request_delay_and_jitter_skip_the_first_operation() {
    let (client, _, clock) = responses(
        vec![empty(), empty(), empty()],
        Configuration::default()
            .with_request_delay_milliseconds(500)
            .with_request_delay_jitter_milliseconds(100),
    );

    fetch(&client).await.unwrap();
    assert_eq!(clock.sleep_calls(), Vec::<u64>::new());

    fetch(&client).await.unwrap();
    fetch(&client).await.unwrap();

    let sleeps = clock.sleep_calls();
    assert_eq!(sleeps.len(), 2);
    assert!(sleeps.iter().all(|sleep| (500..=600).contains(sleep)));
}

#[tokio::test]
async fn window_limit_errors_until_stats_are_reset() {
    let (client, transport, _) = responses(
        vec![empty(), empty(), empty()],
        Configuration::default().with_max_requests_per_window(2),
    );

    fetch(&client).await.unwrap();
    fetch(&client).await.unwrap();
    let error = fetch(&client).await.unwrap_err();

    assert!(matches!(&error, Error::Client { message, .. } if message.contains("reset_stats()")));
    assert_eq!(transport.count(), 2);

    client.reset_stats();
    assert_eq!(fetch(&client).await.unwrap(), 0);
}

#[tokio::test]
async fn follows_redirects_and_resets_the_attempt_counter() {
    let (client, transport, _) = responses(
        vec![
            HttpResponse::new(500, ""),
            HttpResponse::new(302, "").with_header("Location", "/moved/one.json?x=1"),
            HttpResponse::new(500, ""),
            HttpResponse::new(200, r#"[{"a":1}]"#),
        ],
        Configuration::default().with_max_retries(1),
    );

    assert_eq!(fetch(&client).await.unwrap(), 1);
    assert_eq!(
        transport.last().url(),
        "https://opendata.rdw.nl/moved/one.json?x=1"
    );
}

#[tokio::test]
async fn redirect_without_location_fails() {
    let (client, _, _) = responses(vec![HttpResponse::new(302, "")], Configuration::default());

    let error = fetch(&client).await.unwrap_err();

    assert!(
        matches!(&error, Error::Client { message, status: 302 } if message.contains("Location"))
    );
}

#[tokio::test]
async fn redirect_limit_is_enforced() {
    let list = (0..7)
        .map(|index| HttpResponse::new(301, "").with_header("Location", format!("/next{index}")))
        .collect();
    let (client, transport, _) = responses(list, Configuration::default());

    let error = fetch(&client).await.unwrap_err();

    assert!(matches!(&error, Error::Client { message, .. } if message.contains("redirect limit")));
    assert_eq!(transport.count(), 6);
}

#[tokio::test]
async fn cookies_are_captured_replayed_deleted_and_reset_on_403() {
    let (client, transport, _) = responses(
        vec![
            empty()
                .with_header("Set-Cookie", "a=1; Path=/")
                .with_header("Set-Cookie", "b=2"),
            empty().with_header("Set-Cookie", "b="),
            HttpResponse::new(403, ""),
            empty(),
        ],
        Configuration::default().with_max_retries(1),
    );

    fetch(&client).await.unwrap();
    assert_eq!(transport.at(0).header("Cookie"), None);

    fetch(&client).await.unwrap();
    assert_eq!(transport.at(1).header("Cookie"), Some("a=1; b=2"));

    fetch(&client).await.unwrap();
    assert_eq!(transport.at(2).header("Cookie"), Some("a=1"));
    assert_eq!(transport.at(3).header("Cookie"), None);
    assert_eq!(client.stats().session_resets, 1);
}

#[tokio::test]
async fn reset_session_clears_cookies_and_counts() {
    let (client, transport, _) = responses(
        vec![empty().with_header("Set-Cookie", "a=1"), empty()],
        Configuration::default(),
    );

    fetch(&client).await.unwrap();
    client.reset_session();
    fetch(&client).await.unwrap();

    assert_eq!(transport.at(1).header("Cookie"), None);
    assert_eq!(client.stats().session_resets, 1);
}

#[tokio::test]
async fn status_204_maps_to_an_empty_result() {
    let (client, _, _) = responses(vec![HttpResponse::new(204, "")], Configuration::default());

    assert_eq!(fetch(&client).await.unwrap(), 0);
    assert_eq!(client.stats().successes, 1);
}

#[tokio::test]
async fn status_410_and_404_map_to_typed_errors() {
    let (client, _, _) = responses(
        vec![HttpResponse::new(410, "g"), HttpResponse::new(404, "n")],
        Configuration::default(),
    );

    let gone = fetch(&client).await.unwrap_err();
    let missing = fetch(&client).await.unwrap_err();

    assert_eq!(
        gone,
        Error::Gone {
            body: Some("g".to_owned())
        }
    );
    assert!(gone.is_gone() && gone.is_not_found());
    assert_eq!(gone.status(), Some(410));
    assert_eq!(
        missing,
        Error::NotFound {
            body: Some("n".to_owned())
        }
    );
    assert!(missing.is_not_found() && !missing.is_gone());
    assert_eq!(missing.status(), Some(404));
    let stats = client.stats();
    assert_eq!(stats.content_failures, 2);
    assert_eq!(stats.failures, 0);
}

#[tokio::test]
async fn other_4xx_is_a_content_failure_and_5xx_a_failure() {
    let (client, _, _) = responses(
        vec![HttpResponse::new(400, "bad"), HttpResponse::new(502, "")],
        Configuration::default(),
    );

    assert_eq!(fetch(&client).await.unwrap_err().status(), Some(400));
    assert_eq!(fetch(&client).await.unwrap_err().status(), Some(502));

    let stats = client.stats();
    assert_eq!(stats.content_failures, 1);
    assert_eq!(stats.failures, 1);
    assert_eq!(stats.requests, 2);
    assert_eq!(stats.successes, 0);
    assert!(stats.last_request_at.is_some());
}

#[tokio::test]
async fn json_decoding_errors_stay_typed() {
    let (client, _, _) = responses(
        vec![HttpResponse::new(200, "{nope")],
        Configuration::default(),
    );

    assert!(matches!(
        fetch(&client).await.unwrap_err(),
        Error::InvalidResponse(message) if message.contains("decode")
    ));
}

#[tokio::test]
async fn reset_stats_zeroes_the_counters() {
    let (client, _, _) = responses(vec![empty()], Configuration::default());
    fetch(&client).await.unwrap();

    client.reset_stats();

    assert_eq!(client.stats(), rdw_opendata::Stats::default());
}

#[tokio::test]
async fn default_headers_are_merged_over_the_built_in_ones() {
    let (client, transport, _) = responses(
        vec![empty()],
        Configuration::default()
            .with_app_token("tok")
            .with_default_headers([("X-Extra", "yes"), ("accept", "text/json")]),
    );

    fetch(&client).await.unwrap();

    let request = transport.last();
    assert_eq!(request.header("X-Extra"), Some("yes"));
    assert_eq!(request.header("Accept"), Some("text/json"));
    assert_eq!(request.header("X-App-Token"), Some("tok"));
}

#[tokio::test]
async fn invalid_options_are_reported() {
    let invalid = [
        Configuration::default().with_timeout(Duration::ZERO),
        Configuration::default().with_proxy_url("not a url"),
        Configuration::default().with_proxy_url("ftp://proxy.test"),
    ];

    for configuration in invalid {
        assert!(matches!(
            SocrataClient::try_new(configuration.clone()),
            Err(Error::Client { .. })
        ));
        let (client, transport, _) = responses(vec![empty()], configuration);
        assert!(matches!(fetch(&client).await, Err(Error::Client { .. })));
        assert_eq!(transport.count(), 0);
    }

    assert!(
        SocrataClient::try_new(Configuration::default().with_proxy_url("socks5://127.0.0.1:9050"))
            .is_ok()
    );
}

#[test]
fn defaults_are_backward_compatible() {
    let configuration = Configuration::default();

    assert_eq!(configuration.max_retries, 0);
    assert_eq!(configuration.retry_delay_milliseconds, 200);
    assert!(configuration.default_headers.is_empty());
    assert_eq!(configuration.request_delay_milliseconds, 0);
    assert_eq!(configuration.request_delay_jitter_milliseconds, 0);
    assert_eq!(configuration.max_requests_per_window, 0);
    assert_eq!(configuration.proxy_url, None);
}
