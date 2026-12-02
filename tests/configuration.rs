//! Port of `ConfigurationTest`.
#![cfg(test)]

use std::time::Duration;

use rdw_opendata::Configuration;

#[test]
fn defaults_match_documented_constants() {
    let config = Configuration::default();
    assert_eq!(config.app_token, None);
    assert_eq!(config.base_url, Configuration::DEFAULT_BASE_URL);
    assert_eq!(config.user_agent, Configuration::DEFAULT_USER_AGENT);
    assert_eq!(config.timeout, Configuration::DEFAULT_TIMEOUT);
}

#[test]
fn accepts_overrides() {
    let config = Configuration::default()
        .with_app_token("token-123")
        .with_base_url("https://example.test")
        .with_user_agent("agent/1.0")
        .with_timeout(Duration::from_millis(2500));
    assert_eq!(config.app_token.as_deref(), Some("token-123"));
    assert_eq!(config.base_url, "https://example.test");
    assert_eq!(config.user_agent, "agent/1.0");
    assert_eq!(config.timeout, Duration::from_millis(2500));
}
