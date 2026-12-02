//! The shared resilience layer: request delay, retry with backoff, redirects, cookies, window limit and stats.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::DateTime;

use crate::config::Configuration;
use crate::error::{Error, Result};
use crate::transport::{HttpRequest, HttpResponse, HttpTransport};

const MAX_REDIRECTS: u32 = 5;
const MAX_RETRY_AFTER_MILLISECONDS: u64 = 60_000;

/// Boxed future returned by [`Clock::sleep_milliseconds`].
pub type ClockFuture<'a> = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'a>>;

/// Source of sleeping and time, injectable so tests do not have to wait.
pub trait Clock: Send + Sync + std::fmt::Debug {
    /// Sleeps for the given number of milliseconds.
    fn sleep_milliseconds(&self, milliseconds: u64) -> ClockFuture<'_>;

    /// Current time as unix seconds, used to resolve `Retry-After` dates and `last_request_at`.
    fn now(&self) -> f64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |elapsed| elapsed.as_secs_f64())
    }
}

/// Clock backed by `tokio::time::sleep`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TokioClock;

impl Clock for TokioClock {
    fn sleep_milliseconds(&self, milliseconds: u64) -> ClockFuture<'_> {
        Box::pin(async move {
            if milliseconds > 0 {
                tokio::time::sleep(Duration::from_millis(milliseconds)).await;
            }
        })
    }
}

/// Request statistics of a client.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Stats {
    /// Total HTTP requests attempted, including retries and redirects.
    pub requests: u64,
    /// Operations that ended in a successful response.
    pub successes: u64,
    /// Transport style failures (network errors, HTTP 5xx, window limit).
    pub failures: u64,
    /// Content failures: HTTP 4xx answers.
    pub content_failures: u64,
    /// Number of retried attempts.
    pub retries: u64,
    /// Number of session cookie resets.
    pub session_resets: u64,
    /// Unix timestamp (seconds) of the last request attempt.
    pub last_request_at: Option<f64>,
    /// Total time slept for delays and retries, in milliseconds.
    pub total_sleep_ms: f64,
}

static RANDOM_STATE: AtomicU64 = AtomicU64::new(0);

fn next_random() -> u64 {
    let mut current = RANDOM_STATE.load(Ordering::Relaxed);
    if current == 0 {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u8(1);
        current = hasher.finish() | 1;
    }
    current ^= current << 13;
    current ^= current >> 7;
    current ^= current << 17;
    RANDOM_STATE.store(current, Ordering::Relaxed);
    current
}

fn random_int(min: i64, max: i64) -> i64 {
    if max <= min {
        return min;
    }
    let span = (max - min).unsigned_abs() + 1;
    min + i64::try_from(next_random() % span).unwrap_or(0)
}

#[derive(Debug, Default)]
struct State {
    session_cookies: Vec<(String, String)>,
    operation_count: u64,
    stats: Stats,
}

/// Wraps an [`HttpTransport`] with the resilience behaviour of the shared spec.
#[derive(Debug)]
pub(crate) struct Engine {
    transport: Arc<dyn HttpTransport>,
    clock: Arc<dyn Clock>,
    max_retries: u32,
    retry_delay_milliseconds: u64,
    default_headers: Vec<(String, String)>,
    request_delay_milliseconds: u64,
    request_delay_jitter_milliseconds: u64,
    max_requests_per_window: u64,
    state: Mutex<State>,
}

impl Engine {
    pub(crate) fn new(
        configuration: &Configuration,
        transport: Arc<dyn HttpTransport>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            transport,
            clock,
            max_retries: configuration.max_retries,
            retry_delay_milliseconds: configuration.retry_delay_milliseconds,
            default_headers: configuration
                .default_headers
                .iter()
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
            request_delay_milliseconds: configuration.request_delay_milliseconds,
            request_delay_jitter_milliseconds: configuration.request_delay_jitter_milliseconds,
            max_requests_per_window: configuration.max_requests_per_window,
            state: Mutex::new(State::default()),
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn stats(&self) -> Stats {
        self.state().stats.clone()
    }

    pub(crate) fn reset_stats(&self) {
        let mut state = self.state();
        state.operation_count = 0;
        state.stats = Stats::default();
    }

    pub(crate) fn reset_session(&self) {
        let mut state = self.state();
        state.session_cookies.clear();
        state.stats.session_resets += 1;
    }

    pub(crate) async fn get(&self, request: &HttpRequest) -> Result<String> {
        self.apply_request_delay().await;
        self.state().operation_count += 1;

        let mut attempt: u32 = 0;
        let mut redirect_count: u32 = 0;
        let mut current = request.clone();

        loop {
            attempt += 1;

            let outgoing = self.build_request(&current);
            self.track_request_attempt()?;

            let response = match self.transport.send(&outgoing).await {
                Ok(response) => response,
                Err(Error::Transport(message)) => {
                    if self.should_retry_attempt(attempt) {
                        self.state().stats.retries += 1;
                        self.apply_retry_delay(attempt, 0).await;
                        continue;
                    }
                    self.state().stats.failures += 1;
                    return Err(Error::Transport(message));
                }
                Err(error) => {
                    self.state().stats.failures += 1;
                    return Err(error);
                }
            };

            self.capture_session_cookies(&response);

            let status = response.status;

            if is_redirect_status(status) {
                let Some(next) = resolve_redirect(&current, &response) else {
                    self.state().stats.failures += 1;
                    return Err(Error::client_with_status(
                        "RDW redirect response missing Location header",
                        status,
                    ));
                };
                if redirect_count >= MAX_REDIRECTS {
                    self.state().stats.failures += 1;
                    return Err(Error::client_with_status(
                        "RDW redirect limit exceeded",
                        status,
                    ));
                }
                current = next;
                redirect_count += 1;
                attempt = 0;
                continue;
            }

            if should_retry_status(status) && self.should_retry_attempt(attempt) {
                if status == 403 {
                    self.reset_session();
                }
                self.state().stats.retries += 1;
                let retry_after = self.retry_after_milliseconds(status, &response);
                self.apply_retry_delay(attempt, retry_after).await;
                continue;
            }

            if status == 204 {
                self.state().stats.successes += 1;
                return Ok("{}".to_owned());
            }

            if status == 200 {
                self.state().stats.successes += 1;
                return Ok(response.body);
            }

            if status >= 500 {
                self.state().stats.failures += 1;
            } else {
                self.state().stats.content_failures += 1;
            }

            let body = Some(response.body.clone());

            return Err(match status {
                429 => Error::RateLimit {
                    retry_after: self.read_retry_after(&response),
                    body,
                },
                410 => Error::Gone { body },
                404 => Error::NotFound { body },
                _ => Error::Http { status, body },
            });
        }
    }

    fn should_retry_attempt(&self, attempt: u32) -> bool {
        attempt <= self.max_retries
    }

    async fn apply_retry_delay(&self, attempt: u32, retry_after_milliseconds: u64) {
        let mut delay: u64 = 0;

        if self.retry_delay_milliseconds > 0 {
            let factor = 2u64.saturating_pow(attempt.saturating_sub(1).min(30));
            let base_delay = i64::try_from(self.retry_delay_milliseconds.saturating_mul(factor))
                .unwrap_or(i64::MAX / 2);
            let jitter = base_delay / 4;
            delay = u64::try_from((base_delay + random_int(-jitter, jitter)).max(0)).unwrap_or(0);
        }

        let delay = delay.max(retry_after_milliseconds);

        if delay > 0 {
            self.sleep(delay).await;
        }
    }

    fn retry_after_milliseconds(&self, status: u16, response: &HttpResponse) -> u64 {
        if status != 429 && status != 503 {
            return 0;
        }

        self.read_retry_after(response).map_or(0, |duration| {
            u64::try_from(duration.as_millis())
                .unwrap_or(u64::MAX)
                .min(MAX_RETRY_AFTER_MILLISECONDS)
        })
    }

    fn read_retry_after(&self, response: &HttpResponse) -> Option<Duration> {
        let value = response.header("Retry-After")?.trim();
        if value.is_empty() {
            return None;
        }
        if value.bytes().all(|byte| byte.is_ascii_digit()) {
            return value.parse().ok().map(Duration::from_secs);
        }
        let target = DateTime::parse_from_rfc2822(value).ok()?.timestamp();
        let remaining = (target as f64 - self.clock.now()).max(0.0);
        Some(Duration::from_secs_f64(remaining.ceil()))
    }

    async fn apply_request_delay(&self) {
        if self.state().operation_count == 0 || self.request_delay_milliseconds == 0 {
            return;
        }

        let jitter = i64::try_from(self.request_delay_jitter_milliseconds).unwrap_or(i64::MAX);
        let delay =
            self.request_delay_milliseconds + u64::try_from(random_int(0, jitter)).unwrap_or(0);

        self.sleep(delay).await;
    }

    async fn sleep(&self, milliseconds: u64) {
        self.clock.sleep_milliseconds(milliseconds).await;
        self.state().stats.total_sleep_ms += milliseconds as f64;
    }

    fn track_request_attempt(&self) -> Result<()> {
        let mut state = self.state();
        state.stats.requests += 1;
        state.stats.last_request_at = Some(self.clock.now());

        let limit = self.max_requests_per_window;
        if limit > 0 && state.stats.requests > limit {
            state.stats.failures += 1;
            return Err(Error::client(
                "RDW request window limit exceeded; call reset_stats() before sending more requests.",
            ));
        }

        Ok(())
    }

    fn build_request(&self, request: &HttpRequest) -> HttpRequest {
        let mut outgoing = request.clone();

        for (name, value) in &self.default_headers {
            outgoing
                .headers
                .retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
            outgoing.headers.push((name.clone(), value.clone()));
        }

        let state = self.state();
        if !state.session_cookies.is_empty() {
            let cookie = state
                .session_cookies
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join("; ");
            outgoing
                .headers
                .retain(|(name, _)| !name.eq_ignore_ascii_case("cookie"));
            outgoing.headers.push(("Cookie".to_owned(), cookie));
        }

        outgoing
    }

    fn capture_session_cookies(&self, response: &HttpResponse) {
        let mut state = self.state();

        for (header, value) in &response.headers {
            if !header.eq_ignore_ascii_case("set-cookie") {
                continue;
            }

            let pair = value.split(';').next().unwrap_or_default();
            let (name, cookie_value) = pair.split_once('=').unwrap_or((pair, ""));
            let (name, cookie_value) = (name.trim(), cookie_value.trim());

            if name.is_empty() {
                continue;
            }

            if cookie_value.is_empty() {
                state
                    .session_cookies
                    .retain(|(existing, _)| existing != name);
                continue;
            }

            match state
                .session_cookies
                .iter_mut()
                .find(|(existing, _)| existing == name)
            {
                Some(entry) => cookie_value.clone_into(&mut entry.1),
                None => state
                    .session_cookies
                    .push((name.to_owned(), cookie_value.to_owned())),
            }
        }
    }
}

fn should_retry_status(status: u16) -> bool {
    status == 403 || status == 429 || status >= 500
}

fn is_redirect_status(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

fn resolve_redirect(current: &HttpRequest, response: &HttpResponse) -> Option<HttpRequest> {
    let location = response.header("Location")?.trim();
    if location.is_empty() {
        return None;
    }

    let base = reqwest::Url::parse(&current.url()).ok()?;
    let target = base.join(location).ok()?;
    let origin = target.origin().ascii_serialization();

    Some(HttpRequest {
        base_url: origin,
        path: target.path().trim_start_matches('/').to_owned(),
        query: target
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect(),
        headers: current.headers.clone(),
    })
}
