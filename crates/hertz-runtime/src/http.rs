//! Strict, bounded HTTP/1.1 message primitives (initial subset).
//!
//! Supports request lines, token header names, CRLF framing and Content-Length
//! bodies. Chunked transfer coding, upgrades and multipart decoding are not
//! implemented in this first parser and are rejected explicitly.

#![allow(clippy::missing_errors_doc)] // All parser failures use the documented HttpError.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpRequest {
    pub method: String,
    pub target: String,
    pub version: String,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HttpError {
    Incomplete,
    TooLarge,
    Invalid(&'static str),
    Unsupported(&'static str),
}
impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Incomplete => f.write_str("incomplete HTTP request"),
            Self::TooLarge => f.write_str("HTTP request exceeds configured limit"),
            Self::Invalid(message) | Self::Unsupported(message) => f.write_str(message),
        }
    }
}
impl std::error::Error for HttpError {}

/// Parse one complete HTTP/1.1 request, enforcing both total and header limits.
pub fn parse_request(
    input: &[u8],
    max_header_bytes: usize,
    max_body_bytes: usize,
) -> Result<HttpRequest, HttpError> {
    let header_end = input
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or(HttpError::Incomplete)?;
    if header_end + 4 > max_header_bytes {
        return Err(HttpError::TooLarge);
    }
    let header_text = std::str::from_utf8(&input[..header_end])
        .map_err(|_| HttpError::Invalid("HTTP headers are not valid UTF-8"))?;
    let mut lines = header_text.split("\r\n");
    let request_line = lines
        .next()
        .ok_or(HttpError::Invalid("missing request line"))?;
    let mut parts = request_line.split(' ');
    let method = parts
        .next()
        .filter(|part| !part.is_empty())
        .ok_or(HttpError::Invalid("missing HTTP method"))?;
    let target = parts
        .next()
        .filter(|part| !part.is_empty())
        .ok_or(HttpError::Invalid("missing request target"))?;
    let version = parts
        .next()
        .ok_or(HttpError::Invalid("missing HTTP version"))?;
    if parts.next().is_some() {
        return Err(HttpError::Invalid("malformed request line"));
    }
    if version != "HTTP/1.1" && version != "HTTP/1.0" {
        return Err(HttpError::Unsupported("unsupported HTTP version"));
    }
    if !method
        .bytes()
        .all(|byte| byte.is_ascii_alphabetic() || b"!#$%&'*+-.^_`|~".contains(&byte))
    {
        return Err(HttpError::Invalid("invalid HTTP method"));
    }
    let mut headers = BTreeMap::new();
    for line in lines {
        let (name, value) = line
            .split_once(':')
            .ok_or(HttpError::Invalid("malformed HTTP header"))?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte))
        {
            return Err(HttpError::Invalid("invalid HTTP header name"));
        }
        let key = name.to_ascii_lowercase();
        let value = value.trim().to_owned();
        if value
            .bytes()
            .any(|byte| byte.is_ascii_control() && byte != b'\t')
        {
            return Err(HttpError::Invalid(
                "invalid control character in HTTP header value",
            ));
        }
        if headers.insert(key, value).is_some() {
            return Err(HttpError::Unsupported(
                "duplicate HTTP headers are not supported in this parser",
            ));
        }
    }
    if headers.contains_key("transfer-encoding") {
        return Err(HttpError::Unsupported(
            "Transfer-Encoding is not supported; use Content-Length",
        ));
    }
    let content_length = headers.get("content-length").map_or(Ok(0), |value| {
        value
            .parse::<usize>()
            .map_err(|_| HttpError::Invalid("invalid Content-Length"))
    })?;
    if content_length > max_body_bytes {
        return Err(HttpError::TooLarge);
    }
    let body_start = header_end + 4;
    let body_end = body_start
        .checked_add(content_length)
        .ok_or(HttpError::TooLarge)?;
    if input.len() < body_end {
        return Err(HttpError::Incomplete);
    }
    if input.len() > body_end {
        return Err(HttpError::Invalid(
            "bytes remain after the first HTTP request",
        ));
    }
    Ok(HttpRequest {
        method: method.to_owned(),
        target: target.to_owned(),
        version: version.to_owned(),
        headers,
        body: input[body_start..body_end].to_vec(),
    })
}

/// Serialize a response with a computed Content-Length and connection close.
pub fn serialize_response(
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
) -> Result<Vec<u8>, HttpError> {
    if !(100..=599).contains(&status)
        || reason.contains(['\r', '\n'])
        || content_type.contains(['\r', '\n'])
    {
        return Err(HttpError::Invalid(
            "invalid response status or header value",
        ));
    }
    let mut response = format!("HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes();
    response.extend_from_slice(body);
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::{HttpError, parse_request, serialize_response};
    #[test]
    fn parses_bounded_request_and_body() {
        let request = parse_request(
            b"POST /items?q=1 HTTP/1.1\r\nHost: localhost\r\nContent-Length: 3\r\n\r\nabc",
            1024,
            16,
        )
        .expect("parse");
        assert_eq!(request.method, "POST");
        assert_eq!(request.target, "/items?q=1");
        assert_eq!(request.headers["host"], "localhost");
        assert_eq!(request.body, b"abc");
    }
    #[test]
    fn rejects_oversized_body_and_transfer_encoding() {
        assert_eq!(
            parse_request(b"POST / HTTP/1.1\r\nContent-Length: 99\r\n\r\nx", 1024, 8),
            Err(HttpError::TooLarge)
        );
        assert!(matches!(
            parse_request(
                b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
                1024,
                8
            ),
            Err(HttpError::Unsupported(_))
        ));
    }
    #[test]
    fn rejects_duplicate_headers_invalid_lengths_and_trailing_bytes() {
        assert!(matches!(
            parse_request(b"GET / HTTP/1.1\r\nHost: a\r\nHost: b\r\n\r\n", 1024, 8),
            Err(HttpError::Unsupported(_))
        ));
        assert!(matches!(
            parse_request(b"POST / HTTP/1.1\r\nContent-Length: nope\r\n\r\n", 1024, 8),
            Err(HttpError::Invalid(_))
        ));
        assert!(matches!(
            parse_request(b"GET / HTTP/1.1\r\n\r\nextra", 1024, 8),
            Err(HttpError::Invalid(_))
        ));
    }

    #[test]
    fn rejects_header_limit_and_control_characters() {
        assert_eq!(
            parse_request(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n", 8, 8),
            Err(HttpError::TooLarge)
        );
        assert!(matches!(
            parse_request(b"GET / HTTP/1.1\r\nX-Test: ok\x01bad\r\n\r\n", 1024, 8),
            Err(HttpError::Invalid(_))
        ));
    }

    #[test]
    fn rejects_malformed_request_line_and_unsupported_version() {
        assert!(matches!(
            parse_request(b"GET / HTTP/2.0\r\n\r\n", 1024, 8),
            Err(HttpError::Unsupported(_))
        ));
        assert!(matches!(
            parse_request(b"GET / HTTP/1.1 extra\r\n\r\n", 1024, 8),
            Err(HttpError::Invalid(_))
        ));
        assert!(matches!(
            parse_request(b"BAD@ / HTTP/1.1\r\n\r\n", 1024, 8),
            Err(HttpError::Invalid(_))
        ));
    }

    #[test]
    fn response_has_exact_content_length() {
        let response = serialize_response(200, "OK", "text/plain", b"hello").expect("serialize");
        assert!(
            response
                .windows(19)
                .any(|window| window == b"Content-Length: 5\r\n")
        );
        assert!(response.ends_with(b"hello"));
        assert!(serialize_response(200, "OK\r\nInjected: yes", "text/plain", b"").is_err());
    }
}
