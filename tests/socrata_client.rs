//! Port of `SocrataClientTest`.
#![cfg(test)]

pub mod common;

use std::time::Duration;

use common::{client, json_response};
use rdw_opendata::{Configuration, Error, HttpResponse, SoqlParams};
use serde_json::json;

#[tokio::test]
async fn get_rows_decodes_a_json_array() {
    let (client, transport) = client(
        vec![json_response(
            &json!([{"kenteken": "AB-123-C"}, {"kenteken": "XY-987-Z"}]),
        )],
        Configuration::default(),
    );

    let rows = client
        .get_rows(
            "m9d7-ebf2",
            &SoqlParams::from([("handelsbenaming", "GSX-R 1100")]),
        )
        .await
        .unwrap();

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["kenteken"], "AB-123-C");
    assert_eq!(rows[1]["kenteken"], "XY-987-Z");
    let url = transport.last().url();
    assert!(
        url.ends_with("/resource/m9d7-ebf2.json?handelsbenaming=GSX-R%201100"),
        "{url}"
    );
}

#[tokio::test]
async fn get_metadata_returns_an_object() {
    let (client, transport) = client(
        vec![json_response(&json!({"id": "m9d7-ebf2", "name": "Test"}))],
        Configuration::default(),
    );

    let metadata = client.get_metadata("m9d7-ebf2").await.unwrap();

    assert_eq!(metadata["id"], "m9d7-ebf2");
    assert_eq!(metadata["name"], "Test");
    assert!(
        transport
            .last()
            .url()
            .ends_with("/api/views/m9d7-ebf2.json")
    );
}

#[tokio::test]
async fn get_rows_rejects_an_object_response() {
    let (client, _) = client(
        vec![json_response(&json!({"unexpected": true}))],
        Configuration::default(),
    );

    let error = client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::InvalidResponse(_)));
}

#[tokio::test]
async fn sends_app_token_and_user_agent_when_configured() {
    let (client, transport) = client(
        vec![HttpResponse::new(200, "[]")],
        Configuration::default()
            .with_app_token("tok-abc")
            .with_user_agent("custom-agent/2.1"),
    );

    client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap();

    let request = transport.last();
    assert_eq!(request.header("X-App-Token"), Some("tok-abc"));
    assert_eq!(request.header("User-Agent"), Some("custom-agent/2.1"));
    assert_eq!(request.header("Accept"), Some("application/json"));
}

#[tokio::test]
async fn omits_app_token_header_when_not_configured() {
    let (client, transport) = client(vec![HttpResponse::new(200, "[]")], Configuration::default());

    client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap();

    assert_eq!(transport.last().header("X-App-Token"), None);
}

#[tokio::test]
async fn translates_http_429_to_a_rate_limit_error() {
    let (client, _) = client(
        vec![HttpResponse::new(429, "slow down").with_header("Retry-After", "17")],
        Configuration::default(),
    );

    let error = client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap_err();

    assert!(error.is_rate_limit());
    assert_eq!(error.status(), Some(429));
    assert_eq!(error.retry_after(), Some(Duration::from_secs(17)));
    assert_eq!(error.response_body(), Some("slow down"));
}

#[tokio::test]
async fn translates_other_non_2xx_to_an_http_error() {
    let (client, _) = client(
        vec![HttpResponse::new(500, "boom")],
        Configuration::default(),
    );

    let error = client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap_err();

    assert_eq!(
        error,
        Error::Http {
            status: 500,
            body: Some("boom".to_owned())
        }
    );
    assert_eq!(error.status(), Some(500));
    assert_eq!(error.response_body(), Some("boom"));
}

#[tokio::test]
async fn invalid_json_response_is_an_invalid_response_error() {
    let (client, _) = client(
        vec![HttpResponse::new(200, "{not-json")],
        Configuration::default(),
    );

    let error = client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::InvalidResponse(_)));
}

#[tokio::test]
async fn top_level_json_scalar_response_is_an_invalid_response_error() {
    let (client, _) = client(
        vec![HttpResponse::new(200, "\"unexpected\"")],
        Configuration::default(),
    );

    let error = client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap_err();

    assert!(error.to_string().contains("JSON object or list"));
}

#[tokio::test]
async fn retry_after_accepts_an_http_date() {
    let future = std::time::SystemTime::now() + Duration::from_secs(30);
    let timestamp = future
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let date = chrono::DateTime::from_timestamp(i64::try_from(timestamp).unwrap(), 0)
        .unwrap()
        .format("%a, %d %b %Y %H:%M:%S GMT")
        .to_string();
    let (client, _) = client(
        vec![HttpResponse::new(429, "slow").with_header("Retry-After", date)],
        Configuration::default(),
    );

    let error = client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap_err();

    let retry_after = error.retry_after().expect("retry-after parsed");
    assert!(retry_after > Duration::ZERO);
    assert!(retry_after <= Duration::from_secs(60));
}

#[tokio::test]
async fn retry_after_is_none_when_header_is_missing() {
    let (client, _) = client(
        vec![HttpResponse::new(429, "slow")],
        Configuration::default(),
    );

    let error = client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap_err();

    assert!(error.is_rate_limit());
    assert_eq!(error.retry_after(), None);
}

#[tokio::test]
async fn transport_failures_are_reported_as_status_zero() {
    let (client, _) = client(vec![], Configuration::default());

    let error = client
        .get_rows("m9d7-ebf2", &SoqlParams::new())
        .await
        .unwrap_err();

    assert!(matches!(error, Error::Transport(_)));
    assert_eq!(error.status(), Some(0));
}
