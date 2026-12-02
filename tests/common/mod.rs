#![allow(dead_code, missing_docs)]

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use rdw_opendata::{
    Configuration, Error, HttpRequest, HttpResponse, HttpTransport, QueryBuilder, Rdw,
    SocrataClient, SoqlParams, TransportFuture, records::RegisteredVehicle,
};

/// Replays queued responses and records every request it receives.
#[derive(Debug, Default)]
pub struct SpyTransport {
    responses: Mutex<VecDeque<Result<HttpResponse, Error>>>,
    requests: Mutex<Vec<HttpRequest>>,
}

impl SpyTransport {
    pub fn new(responses: Vec<HttpResponse>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(responses.into_iter().map(Ok).collect()),
            requests: Mutex::default(),
        })
    }

    pub fn from_results(results: Vec<Result<HttpResponse, Error>>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(results.into()),
            requests: Mutex::default(),
        })
    }

    pub fn count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    pub fn at(&self, index: usize) -> HttpRequest {
        self.requests
            .lock()
            .unwrap()
            .get(index)
            .unwrap_or_else(|| panic!("SpyTransport: no request at index {index}."))
            .clone()
    }

    pub fn last(&self) -> HttpRequest {
        let count = self.count();
        assert!(count > 0, "SpyTransport: no requests captured.");
        self.at(count - 1)
    }
}

impl HttpTransport for SpyTransport {
    fn send<'a>(&'a self, request: &'a HttpRequest) -> TransportFuture<'a> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(request.clone());
            self.responses
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_else(|| Err(Error::Transport("No more queued responses.".to_owned())))
        })
    }
}

pub fn json_response(body: &serde_json::Value) -> HttpResponse {
    HttpResponse::new(200, body.to_string())
}

pub fn client(
    responses: Vec<HttpResponse>,
    configuration: Configuration,
) -> (SocrataClient, Arc<SpyTransport>) {
    let transport = SpyTransport::new(responses);
    (
        SocrataClient::with_transport(configuration, transport.clone()),
        transport,
    )
}

pub fn rdw(responses: Vec<HttpResponse>) -> (Rdw, Arc<SpyTransport>) {
    let transport = SpyTransport::new(responses);
    (
        Rdw::with_transport(Configuration::default(), transport.clone()),
        transport,
    )
}

pub fn builder(
    responses: Vec<HttpResponse>,
) -> (QueryBuilder<RegisteredVehicle>, Arc<SpyTransport>) {
    let (rdw, transport) = rdw(responses);
    (rdw.registered_vehicles(), transport)
}

pub fn params<R: rdw_opendata::Record>(builder: &QueryBuilder<R>) -> SoqlParams {
    builder
        .to_soql_params()
        .expect("query builds without errors")
}

pub fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|error| panic!("fixture {name}: {error}"))
}

pub fn fixture_json(name: &str) -> serde_json::Value {
    serde_json::from_str(&fixture(name)).unwrap()
}
