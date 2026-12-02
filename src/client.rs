//! The thin Socrata client: builds requests, decodes JSON and raises typed errors.

use serde_json::Value;
use std::sync::Arc;

use crate::config::Configuration;
use crate::data::Row;
use crate::error::{Error, Result};
use crate::query::SoqlParams;
use crate::resilience::{Clock, Engine, Stats, TokioClock};
use crate::transport::{HttpRequest, HttpTransport, ReqwestTransport};

/// A thin client that talks to `opendata.rdw.nl`.
///
/// It sends the right headers, decodes JSON and applies the shared resilience
/// options of [`Configuration`] (retries, backoff, delays, request window,
/// redirects, cookies and [`Stats`]). HTTP 429 is retried first and surfaces
/// as [`Error::RateLimit`] (with the `Retry-After` header extracted) only when
/// the retries are exhausted. 404 and 410 are [`Error::NotFound`] and
/// [`Error::Gone`], any other non-2xx response is [`Error::Http`].
#[derive(Debug, Clone)]
pub struct SocrataClient {
    configuration: Configuration,
    transport: Arc<dyn HttpTransport>,
    engine: Arc<Engine>,
}

impl SocrataClient {
    /// Creates a client using the default reqwest transport.
    ///
    /// Invalid options are reported by the first request. Use [`SocrataClient::try_new`]
    /// to fail early.
    #[must_use]
    pub fn new(configuration: Configuration) -> Self {
        let transport = Arc::new(ReqwestTransport::new(&configuration));
        Self::with_transport(configuration, transport)
    }

    /// Creates a client using the default reqwest transport after validating the options.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Client`] when the configuration is invalid.
    pub fn try_new(configuration: Configuration) -> Result<Self> {
        configuration.validate()?;
        Ok(Self::new(configuration))
    }

    /// Creates a client with a custom transport, for tests or custom HTTP stacks.
    ///
    /// The transport must not follow redirects itself.
    pub fn with_transport(configuration: Configuration, transport: Arc<dyn HttpTransport>) -> Self {
        let engine = Arc::new(Engine::new(
            &configuration,
            Arc::clone(&transport),
            Arc::new(TokioClock),
        ));
        Self {
            configuration,
            transport,
            engine,
        }
    }

    /// Replaces the clock used for sleeping and time. Statistics and cookies start fresh.
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.engine = Arc::new(Engine::new(
            &self.configuration,
            Arc::clone(&self.transport),
            clock,
        ));
        self
    }

    /// The configuration in use.
    #[must_use]
    pub fn configuration(&self) -> &Configuration {
        &self.configuration
    }

    /// Request statistics since creation or the last [`SocrataClient::reset_stats`].
    #[must_use]
    pub fn stats(&self) -> Stats {
        self.engine.stats()
    }

    /// Resets the statistics, which also restarts the request window.
    pub fn reset_stats(&self) {
        self.engine.reset_stats();
    }

    /// Clears the session cookies.
    pub fn reset_session(&self) {
        self.engine.reset_session();
    }
    /// Fetches rows from a Socrata dataset.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the request fails, RDW answers with a non-success status, or the payload is not a list of rows.
    pub async fn get_rows(&self, dataset_id: &str, query: &SoqlParams) -> Result<Vec<Row>> {
        let payload = self
            .request(format!("resource/{dataset_id}.json"), query.clone())
            .await?;
        if matches!(&payload, Value::Object(object) if object.is_empty()) {
            return Ok(Vec::new());
        }
        let Value::Array(items) = payload else {
            return Err(Error::InvalidResponse(
                "Expected a list of rows from Socrata, got an object.".to_owned(),
            ));
        };
        items
            .into_iter()
            .map(|item| match item {
                Value::Object(row) => Ok(row),
                _ => Err(Error::InvalidResponse(
                    "Expected every Socrata row to be an object.".to_owned(),
                )),
            })
            .collect()
    }

    /// Fetches a dataset's metadata document.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the request fails, RDW answers with a non-success status, or the payload is not an object.
    pub async fn get_metadata(&self, dataset_id: &str) -> Result<Row> {
        match self
            .request(format!("api/views/{dataset_id}.json"), SoqlParams::new())
            .await?
        {
            Value::Object(metadata) => Ok(metadata),
            _ => Err(Error::InvalidResponse(
                "Expected a metadata object from Socrata, got a list.".to_owned(),
            )),
        }
    }

    async fn request(&self, path: String, query: SoqlParams) -> Result<Value> {
        self.configuration.validate()?;
        let request = HttpRequest {
            base_url: self.configuration.base_url.clone(),
            path,
            query: query.into_pairs(),
            headers: self.headers(),
        };
        let body = self.engine.get(&request).await?;
        Self::decode(&body)
    }

    fn decode(body: &str) -> Result<Value> {
        let decoded: Value = serde_json::from_str(body).map_err(|error| {
            Error::InvalidResponse(format!("Failed to decode RDW JSON response: {error}"))
        })?;
        match decoded {
            Value::Array(_) | Value::Object(_) => Ok(decoded),
            _ => Err(Error::InvalidResponse(
                "Expected a JSON object or list from RDW, got a scalar.".to_owned(),
            )),
        }
    }

    fn headers(&self) -> Vec<(String, String)> {
        let mut headers = vec![
            ("Accept".to_owned(), "application/json".to_owned()),
            (
                "User-Agent".to_owned(),
                self.configuration.user_agent.clone(),
            ),
        ];
        if let Some(token) = &self.configuration.app_token {
            headers.push(("X-App-Token".to_owned(), token.clone()));
        }
        headers
    }
}
