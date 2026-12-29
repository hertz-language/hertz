//! URL component and query parsing for HTTP request targets.
//!
//! This deliberately implements a small, explicit subset: absolute URLs and
//! origin-form request targets. It does not claim full WHATWG URL conformance.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParsedUrl {
    pub scheme: Option<String>,
    pub authority: Option<String>,
    pub path: String,
    pub query: BTreeMap<String, Vec<String>>,
    pub fragment: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UrlError {
    Empty,
    InvalidScheme,
    MissingAuthority,
    InvalidPercentEncoding,
    InvalidUtf8,
}

impl std::fmt::Display for UrlError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::Empty => "URL is empty",
            Self::InvalidScheme => "URL scheme is invalid",
            Self::MissingAuthority => "absolute URL is missing authority",
            Self::InvalidPercentEncoding => "URL contains invalid percent encoding",
            Self::InvalidUtf8 => "URL component is not valid UTF-8",
        };
        formatter.write_str(message)
    }
}
impl std::error::Error for UrlError {}

/// Parse an absolute URL or an origin-form request target.
/// Query values preserve repeated keys and their original order.
///
/// # Errors
/// Returns an error for an empty URL, invalid scheme/authority, malformed
/// percent escapes or decoded components that are not valid UTF-8.
pub fn parse(input: &str) -> Result<ParsedUrl, UrlError> {
    if input.is_empty() {
        return Err(UrlError::Empty);
    }
    let (without_fragment, fragment) = match input.split_once('#') {
        Some((before, after)) => (before, Some(decode_component(after, false)?)),
        None => (input, None),
    };
    let (without_query, raw_query) = match without_fragment.split_once('?') {
        Some((before, after)) => (before, Some(after)),
        None => (without_fragment, None),
    };

    let (scheme, authority, path) = if let Some((candidate, rest)) = without_query.split_once("://")
    {
        if !valid_scheme(candidate) {
            return Err(UrlError::InvalidScheme);
        }
        let (authority, path) = match rest.split_once('/') {
            Some((authority, path)) => (authority, format!("/{path}")),
            None => (rest, "/".to_owned()),
        };
        if authority.is_empty() {
            return Err(UrlError::MissingAuthority);
        }
        (
            Some(candidate.to_ascii_lowercase()),
            Some(authority.to_owned()),
            path,
        )
    } else {
        if without_query.starts_with("//") {
            return Err(UrlError::MissingAuthority);
        }
        (
            None,
            None,
            if without_query.is_empty() {
                "/".into()
            } else {
                without_query.into()
            },
        )
    };

    let mut query = BTreeMap::<String, Vec<String>>::new();
    if let Some(raw_query) = raw_query
        && !raw_query.is_empty()
    {
        for pair in raw_query.split('&') {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            query
                .entry(decode_component(key, true)?)
                .or_default()
                .push(decode_component(value, true)?);
        }
    }

    Ok(ParsedUrl {
        scheme,
        authority,
        path,
        query,
        fragment,
    })
}

fn valid_scheme(value: &str) -> bool {
    let mut bytes = value.bytes();
    matches!(bytes.next(), Some(first) if first.is_ascii_alphabetic())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
}

fn decode_component(input: &str, plus_as_space: bool) -> Result<String, UrlError> {
    let bytes = input.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' => {
                let high = bytes.get(index + 1).and_then(|byte| hex(*byte));
                let low = bytes.get(index + 2).and_then(|byte| hex(*byte));
                let (Some(high), Some(low)) = (high, low) else {
                    return Err(UrlError::InvalidPercentEncoding);
                };
                output.push((high << 4) | low);
                index += 3;
            }
            b'+' if plus_as_space => {
                output.push(b' ');
                index += 1;
            }
            byte => {
                output.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(output).map_err(|_| UrlError::InvalidUtf8)
}

fn hex(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{UrlError, parse};

    #[test]
    fn parses_absolute_url_components_and_repeated_query_keys() {
        let url = parse("https://example.com:8443/a%20b?tag=one&tag=two&q=hello+world#part")
            .expect("valid URL");
        assert_eq!(url.scheme.as_deref(), Some("https"));
        assert_eq!(url.authority.as_deref(), Some("example.com:8443"));
        assert_eq!(url.path, "/a%20b");
        assert_eq!(url.query["tag"], vec!["one", "two"]);
        assert_eq!(url.query["q"], vec!["hello world"]);
        assert_eq!(url.fragment.as_deref(), Some("part"));
    }

    #[test]
    fn parses_origin_form_and_empty_query_values() {
        let url = parse("/search?flag&empty=&x=1").expect("request target");
        assert_eq!(url.scheme, None);
        assert_eq!(url.path, "/search");
        assert_eq!(url.query["flag"], vec![""]);
        assert_eq!(url.query["empty"], vec![""]);
    }

    #[test]
    fn rejects_invalid_scheme_authority_percent_encoding_and_utf8() {
        assert_eq!(parse("1http://example.com"), Err(UrlError::InvalidScheme));
        assert_eq!(parse("https:///path"), Err(UrlError::MissingAuthority));
        assert_eq!(parse("/x?bad=%Q0"), Err(UrlError::InvalidPercentEncoding));
        assert_eq!(parse("/x?bad=%FF"), Err(UrlError::InvalidUtf8));
        assert_eq!(parse(""), Err(UrlError::Empty));
    }
}
