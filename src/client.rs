//! The thin Socrata client: builds requests, decodes JSON and raises typed errors.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::DateTime;
use serde_json::Value;

use crate::config::Configuration;
use crate::data::Row;
use crate::error::{Error, Result};
use crate::query::SoqlParams;
use crate::transport::{HttpRequest, HttpResponse, HttpTransport, ReqwestTransport};

/// A thin client that talks to `opendata.rdw.nl`.
///
/// It sends the right headers, decodes JSON and raises [`Error::RateLimit`]
/// (with the `Retry-After` header extracted) on HTTP 429 and [`Error::Http`]
/// on any other non-2xx response.
#[derive(Debug, Clone)]
pub struct SocrataClient {
    configuration: Configuration,
    transport: Arc<dyn HttpTransport>,
}

impl SocrataClient {
    /// Creates a client using the default reqwest transport.
    pub fn new(configuration: Configuration) -> Self {
        let transport = Arc::new(ReqwestTransport::new(&configuration));
        Self {
            configuration,
            transport,
        }
    }

    /// Creates a client with a custom transport, for tests or custom HTTP stacks.
    pub fn with_transport(configuration: Configuration, transport: Arc<dyn HttpTransport>) -> Self {
        Self {
            configuration,
            transport,
        }
    }

    /// The configuration in use.
    pub fn configuration(&self) -> &Configuration {
        &self.configuration
    }

    /// Fetches rows from a Socrata dataset.
    pub async fn get_rows(&self, dataset_id: &str, query: &SoqlParams) -> Result<Vec<Row>> {
        let payload = self
            .request(format!("resource/{dataset_id}.json"), query.clone())
            .await?;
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
        let request = HttpRequest {
            base_url: self.configuration.base_url.clone(),
            path,
            query: query.into_pairs(),
            headers: self.headers(),
        };
        let response = self.transport.send(&request).await?;
        Self::decode(&response)
    }

    fn decode(response: &HttpResponse) -> Result<Value> {
        let status = response.status;
        if status == 429 {
            return Err(Error::RateLimit {
                retry_after: Self::read_retry_after(response),
                body: Some(response.body.clone()),
            });
        }
        if !(200..300).contains(&status) {
            return Err(Error::Http {
                status,
                body: Some(response.body.clone()),
            });
        }
        let decoded: Value = serde_json::from_str(&response.body).map_err(|_| {
            Error::InvalidResponse("Failed to decode RDW JSON response.".to_owned())
        })?;
        match decoded {
            Value::Array(_) | Value::Object(_) => Ok(decoded),
            _ => Err(Error::InvalidResponse(
                "Expected a JSON object or list from RDW, got a scalar.".to_owned(),
            )),
        }
    }

    fn read_retry_after(response: &HttpResponse) -> Option<Duration> {
        let header = response.header("Retry-After")?.trim();
        if header.is_empty() {
            return None;
        }
        if header.bytes().all(|byte| byte.is_ascii_digit()) {
            return header.parse().ok().map(Duration::from_secs);
        }
        let target = DateTime::parse_from_rfc2822(header).ok()?.timestamp();
        let now =
            i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs()).ok()?;
        Some(Duration::from_secs(
            u64::try_from((target - now).max(0)).ok()?,
        ))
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
