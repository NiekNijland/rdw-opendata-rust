//! Client configuration.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::error::{Error, Result};

/// Settings for the HTTP layer: app token, base URL, user agent, timeout and resilience options.
///
/// ```
/// use std::time::Duration;
/// use rdw_opendata::Configuration;
///
/// let configuration = Configuration::default()
///     .with_app_token("YOUR_SOCRATA_APP_TOKEN")
///     .with_user_agent("your-app/1.0")
///     .with_timeout(Duration::from_secs(10));
/// assert_eq!(configuration.app_token.as_deref(), Some("YOUR_SOCRATA_APP_TOKEN"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Configuration {
    /// Optional Socrata app token, sent as `X-App-Token`. Raises the rate limit.
    pub app_token: Option<String>,
    /// Base URL of the Socrata host.
    pub base_url: String,
    /// Value of the `User-Agent` header.
    pub user_agent: String,
    /// Per-request timeout (the shared `request_timeout_seconds` option), must be greater than zero.
    pub timeout: Duration,
    /// Retries on transport errors and HTTP 403, 429 and 5xx responses. `0` means a single attempt.
    pub max_retries: u32,
    /// Base backoff in milliseconds, doubled per attempt with 25% jitter. `0` disables the backoff.
    pub retry_delay_milliseconds: u64,
    /// Headers merged over `Accept`, `User-Agent` and `X-App-Token`.
    pub default_headers: BTreeMap<String, String>,
    /// Delay between operations in milliseconds, never before the first one.
    pub request_delay_milliseconds: u64,
    /// Random extra delay (0 to this value) added to the request delay, in milliseconds.
    pub request_delay_jitter_milliseconds: u64,
    /// Requests allowed before `reset_stats()` must be called, `0` for unlimited.
    pub max_requests_per_window: u64,
    /// Optional proxy URL using `http://`, `https://` or `socks5://`.
    pub proxy_url: Option<String>,
}

impl Configuration {
    /// Default Socrata host.
    pub const DEFAULT_BASE_URL: &'static str = "https://opendata.rdw.nl";
    /// Default `User-Agent` header value.
    pub const DEFAULT_USER_AGENT: &'static str = "nieknijland/rdw-opendata-rust";
    /// Default request timeout.
    pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

    /// Sets the Socrata app token.
    #[must_use]
    pub fn with_app_token<S: Into<String>>(mut self, app_token: S) -> Self {
        self.app_token = Some(app_token.into());
        self
    }

    /// Sets the base URL.
    #[must_use]
    pub fn with_base_url<S: Into<String>>(mut self, base_url: S) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Sets the user agent.
    #[must_use]
    pub fn with_user_agent<S: Into<String>>(mut self, user_agent: S) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    /// Sets the request timeout.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Sets the maximum number of retries.
    #[must_use]
    pub fn with_max_retries(mut self, retries: u32) -> Self {
        self.max_retries = retries;
        self
    }

    /// Sets the base retry delay in milliseconds.
    #[must_use]
    pub fn with_retry_delay_milliseconds(mut self, milliseconds: u64) -> Self {
        self.retry_delay_milliseconds = milliseconds;
        self
    }

    /// Replaces the extra default request headers.
    #[must_use]
    pub fn with_default_headers<K, V, S: IntoIterator<Item = (K, V)>>(mut self, headers: S) -> Self
    where
        K: Into<String>,
        V: Into<String>,
    {
        self.default_headers = headers
            .into_iter()
            .map(|(name, value)| (name.into(), value.into()))
            .collect();
        self
    }

    /// Sets the delay between operations in milliseconds.
    #[must_use]
    pub fn with_request_delay_milliseconds(mut self, milliseconds: u64) -> Self {
        self.request_delay_milliseconds = milliseconds;
        self
    }

    /// Sets the random jitter added to the request delay in milliseconds.
    #[must_use]
    pub fn with_request_delay_jitter_milliseconds(mut self, milliseconds: u64) -> Self {
        self.request_delay_jitter_milliseconds = milliseconds;
        self
    }

    /// Sets the maximum number of requests per window, `0` for unlimited.
    #[must_use]
    pub fn with_max_requests_per_window(mut self, requests: u64) -> Self {
        self.max_requests_per_window = requests;
        self
    }

    /// Sets the proxy URL.
    #[must_use]
    pub fn with_proxy_url<S: Into<String>>(mut self, proxy_url: S) -> Self {
        self.proxy_url = Some(proxy_url.into());
        self
    }

    /// Checks the options.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Client`] when the timeout is zero or the proxy URL does not use
    /// `http://`, `https://` or `socks5://` with a host.
    pub fn validate(&self) -> Result<()> {
        if self.timeout.is_zero() {
            return Err(Error::client("timeout must be greater than 0"));
        }

        if let Some(proxy_url) = &self.proxy_url {
            let url = reqwest::Url::parse(proxy_url).map_err(|error| {
                Error::client(format!("proxy_url must be a valid URL: {error}"))
            })?;
            if !matches!(url.scheme(), "http" | "https" | "socks5") || url.host_str().is_none() {
                return Err(Error::client(
                    "proxy_url must use http://, https:// or socks5:// with a host",
                ));
            }
        }

        Ok(())
    }
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            app_token: None,
            base_url: Self::DEFAULT_BASE_URL.to_owned(),
            user_agent: Self::DEFAULT_USER_AGENT.to_owned(),
            timeout: Self::DEFAULT_TIMEOUT,
            max_retries: 0,
            retry_delay_milliseconds: 200,
            default_headers: BTreeMap::new(),
            request_delay_milliseconds: 0,
            request_delay_jitter_milliseconds: 0,
            max_requests_per_window: 0,
            proxy_url: None,
        }
    }
}
