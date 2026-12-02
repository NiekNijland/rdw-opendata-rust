//! Typed errors for every failure the crate can report.

use std::time::Duration;

/// Everything that can go wrong while talking to RDW or building a query.
///
/// Rate limiting is its own variant so callers can back off using
/// [`Error::retry_after`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// RDW answered with a non-2xx status other than 429.
    #[error("RDW returned HTTP {status}.")]
    Http {
        /// HTTP status code.
        status: u16,
        /// Raw response body, when available.
        body: Option<String>,
    },
    /// RDW answered with HTTP 404.
    #[error("RDW returned HTTP 404.")]
    NotFound {
        /// Raw response body, when available.
        body: Option<String>,
    },
    /// RDW answered with HTTP 410.
    #[error("RDW returned HTTP 410.")]
    Gone {
        /// Raw response body, when available.
        body: Option<String>,
    },
    /// Invalid configuration, redirect failure or request window limit.
    #[error("{message}")]
    Client {
        /// Human readable message.
        message: String,
        /// HTTP status code when the error originated from a response, otherwise `0`.
        status: u16,
    },
    /// RDW answered with HTTP 429 and the retries were exhausted.
    #[error("RDW rate limit exceeded (HTTP 429).")]
    RateLimit {
        /// Seconds to wait, extracted from the `Retry-After` header.
        retry_after: Option<Duration>,
        /// Raw response body, when available.
        body: Option<String>,
    },
    /// The request never produced a response (DNS, TLS, timeout, ...).
    #[error("RDW request failed: {0}")]
    Transport(String),
    /// The response was not shaped the way Socrata documents it.
    #[error("{0}")]
    InvalidResponse(String),
    /// No dataset is registered with this Socrata id.
    #[error("No dataset registered with id \"{0}\".")]
    DatasetIdNotFound(String),
    /// No dataset is registered with this public name.
    #[error("No dataset registered with public name \"{0}\".")]
    DatasetNameNotFound(String),
    /// A query builder method received an argument it cannot encode.
    #[error("{0}")]
    InvalidQuery(String),
    /// A dataset schema or vocabulary is internally inconsistent.
    #[error("{0}")]
    InvalidSchema(String),
    /// A relation cannot be resolved because the source record lacks a join key.
    #[error("Cannot resolve relation: source record property \"{0}\" is missing.")]
    MissingRelationKey(&'static str),
}

impl Error {
    /// Creates a client error without a status code.
    #[must_use]
    pub fn client<S: Into<String>>(message: S) -> Self {
        Self::Client {
            message: message.into(),
            status: 0,
        }
    }

    /// Creates a client error with a status code.
    #[must_use]
    pub fn client_with_status<S: Into<String>>(message: S, status: u16) -> Self {
        Self::Client {
            message: message.into(),
            status,
        }
    }

    /// HTTP status code, when the error originated from an HTTP response.
    ///
    /// Transport failures report `0`.
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Http { status, .. } | Self::Client { status, .. } => Some(*status),
            Self::RateLimit { .. } => Some(429),
            Self::NotFound { .. } => Some(404),
            Self::Gone { .. } => Some(410),
            Self::Transport(_) => Some(0),
            _ => None,
        }
    }

    /// How long RDW asked the caller to wait, for rate limit errors.
    #[must_use]
    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Self::RateLimit { retry_after, .. } => *retry_after,
            _ => None,
        }
    }

    /// Whether this is an HTTP 429 rate limit error.
    #[must_use]
    pub fn is_rate_limit(&self) -> bool {
        matches!(self, Self::RateLimit { .. })
    }

    /// Whether this is an HTTP 404 or 410 error.
    #[must_use]
    pub fn is_not_found(&self) -> bool {
        matches!(self, Self::NotFound { .. } | Self::Gone { .. })
    }

    /// Whether this is an HTTP 410 error.
    #[must_use]
    pub fn is_gone(&self) -> bool {
        matches!(self, Self::Gone { .. })
    }

    /// The raw response body, for HTTP, 404, 410 and rate limit errors.
    #[must_use]
    pub fn response_body(&self) -> Option<&str> {
        match self {
            Self::Http { body, .. }
            | Self::NotFound { body }
            | Self::Gone { body }
            | Self::RateLimit { body, .. } => body.as_deref(),
            _ => None,
        }
    }
}

/// Convenience alias used throughout the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
