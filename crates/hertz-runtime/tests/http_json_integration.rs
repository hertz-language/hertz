use hertz_runtime::{Value, http, json};

#[test]
fn bounded_http_json_request_and_response_round_trip() {
    let body = br#"{"name":"Hertz","active":true}"#;
    let mut request = format!(
        "POST /health HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .into_bytes();
    request.extend_from_slice(body);

    let parsed = http::parse_request(&request, 1024, 1024).expect("bounded HTTP request");
    let payload = json::parse(&parsed.body, 1024).expect("JSON request body");
    let object = payload.as_dict().expect("JSON object");
    assert_eq!(object.get("name"), Some(&Value::Str("Hertz".into())));
    assert_eq!(object.get("active"), Some(&Value::Bool(true)));

    let response_body = json::stringify(&payload, 1024).expect("JSON response body");
    let response = http::serialize_response(200, "OK", "application/json", &response_body)
        .expect("HTTP response");
    assert!(response.starts_with(b"HTTP/1.1 200 OK\r\n"));
    assert!(response.ends_with(br#"{"active":true,"name":"Hertz"}"#));
}

#[test]
fn oversized_http_json_body_is_rejected_before_json_decode() {
    let request = b"POST / HTTP/1.1\r\nContent-Length: 12\r\n\r\n{";
    assert!(matches!(
        http::parse_request(request, 128, 8),
        Err(http::HttpError::TooLarge)
    ));
}
