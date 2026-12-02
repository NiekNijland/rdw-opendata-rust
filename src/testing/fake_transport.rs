use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::data::Row;
use crate::error::Error;
use crate::query::SoqlParams;
use crate::transport::{HttpRequest, HttpResponse, HttpTransport, TransportFuture};

/// A request the [`FakeTransport`] served.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedRequest {
    /// Socrata dataset id the request targeted.
    pub dataset: String,
    /// The `$select` / `$where` / ... parameters that were sent.
    pub query: SoqlParams,
}

#[derive(Debug, Default)]
struct State {
    rows: BTreeMap<String, Vec<Row>>,
    failures: BTreeMap<String, Error>,
    requests: Vec<RecordedRequest>,
}

/// In-memory [`HttpTransport`]: serves pre-seeded rows per dataset and never
/// touches the network.
///
/// Query parameters are recorded for assertions but do not filter the
/// returned rows. Seed exactly what the call should see.
#[derive(Debug, Default)]
pub struct FakeTransport {
    state: Mutex<State>,
}

impl FakeTransport {
    /// Creates an empty fake transport.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Replaces the rows served for a dataset.
    pub fn set_rows(&self, dataset_id: &str, rows: Vec<Row>) {
        self.state().rows.insert(dataset_id.to_owned(), rows);
    }

    /// Makes every request for a dataset fail with `error` until cleared.
    pub fn fail_with(&self, dataset_id: &str, error: Error) {
        self.state().failures.insert(dataset_id.to_owned(), error);
    }

    /// Stops failing requests for a dataset.
    pub fn clear_failure(&self, dataset_id: &str) {
        self.state().failures.remove(dataset_id);
    }

    /// Every row request served so far, in order.
    pub fn recorded_requests(&self) -> Vec<RecordedRequest> {
        self.state().requests.clone()
    }
}

impl HttpTransport for FakeTransport {
    fn send<'a>(&'a self, request: &'a HttpRequest) -> TransportFuture<'a> {
        Box::pin(async move {
            let Some(dataset) = request
                .path
                .strip_prefix("resource/")
                .and_then(|rest| rest.strip_suffix(".json"))
            else {
                return Err(Error::InvalidResponse(
                    "FakeTransport does not support metadata fetches.".to_owned(),
                ));
            };
            let mut state = self.state();
            state.requests.push(RecordedRequest {
                dataset: dataset.to_owned(),
                query: request.query.iter().cloned().collect(),
            });
            let outcome = state.failures.get(dataset).map_or_else(
                || Ok(state.rows.get(dataset).cloned().unwrap_or_default()),
                |error| Err(error.clone()),
            );
            drop(state);
            let rows = outcome?;
            let body = serde_json::to_string(&rows).map_err(|error| {
                Error::InvalidResponse(format!("Unable to serialize rows: {error}"))
            })?;
            Ok(HttpResponse::new(200, body))
        })
    }
}
