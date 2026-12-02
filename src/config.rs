//! Client configuration.

use std::time::Duration;

/// Settings for the HTTP layer: app token, base URL, user agent and timeout.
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
    /// Per-request timeout.
    pub timeout: Duration,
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
    pub fn with_app_token(mut self, app_token: impl Into<String>) -> Self {
        self.app_token = Some(app_token.into());
        self
    }

    /// Sets the base URL.
    #[must_use]
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Sets the user agent.
    #[must_use]
    pub fn with_user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    /// Sets the request timeout.
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            app_token: None,
            base_url: Self::DEFAULT_BASE_URL.to_owned(),
            user_agent: Self::DEFAULT_USER_AGENT.to_owned(),
            timeout: Self::DEFAULT_TIMEOUT,
        }
    }
}
