//! Tests for the HTTP seam types.
#![cfg(test)]

use rdw_opendata::{HttpRequest, HttpResponse, SoqlParams};

fn request(query: Vec<(&str, &str)>) -> HttpRequest {
    HttpRequest {
        base_url: "https://opendata.rdw.nl/".to_owned(),
        path: "resource/m9d7-ebf2.json".to_owned(),
        query: query
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect(),
        headers: vec![("X-App-Token".to_owned(), "abc".to_owned())],
    }
}

#[test]
fn url_percent_encodes_keys_and_values() {
    let url = request(vec![("$where", "merk = 'A&B'")]).url();

    assert_eq!(
        url,
        "https://opendata.rdw.nl/resource/m9d7-ebf2.json?%24where=merk%20%3D%20%27A%26B%27"
    );
}

#[test]
fn url_without_a_query_has_no_question_mark() {
    assert_eq!(
        request(vec![]).url(),
        "https://opendata.rdw.nl/resource/m9d7-ebf2.json"
    );
}

#[test]
fn headers_are_looked_up_case_insensitively() {
    assert_eq!(request(vec![]).header("x-app-token"), Some("abc"));
    let response = HttpResponse::new(429, "").with_header("Retry-After", "3");
    assert_eq!(response.header("retry-after"), Some("3"));
}

#[test]
fn soql_params_keep_insertion_order_and_replace_duplicates() {
    let mut params = SoqlParams::from([("$b", "1"), ("$a", "2")]);
    params.insert("$b", "3");

    assert_eq!(params.len(), 2);
    assert_eq!(
        params.iter().collect::<Vec<_>>(),
        [("$b", "3"), ("$a", "2")]
    );
    params.remove("$b");
    assert_eq!(params.get("$b"), None);
}
