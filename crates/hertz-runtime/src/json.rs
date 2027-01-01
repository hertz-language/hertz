//! Bounded JSON parsing and serialization for the initial Hertz runtime value model.
//!
//! JSON objects map to string-keyed dictionaries. JSON arrays map to lists.
//! Values outside the current Hertz value model are rejected rather than coerced.

use std::collections::BTreeMap;

use crate::Value;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JsonError {
    InputTooLarge { limit: usize },
    OutputTooLarge { limit: usize },
    Invalid(String),
    UnsupportedValue(&'static str),
}

impl std::fmt::Display for JsonError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InputTooLarge { limit } => write!(formatter, "JSON input exceeds {limit} bytes"),
            Self::OutputTooLarge { limit } => {
                write!(formatter, "JSON output exceeds {limit} bytes")
            }
            Self::Invalid(message) => write!(formatter, "invalid JSON: {message}"),
            Self::UnsupportedValue(kind) => {
                write!(formatter, "cannot serialize Hertz {kind} as JSON")
            }
        }
    }
}
impl std::error::Error for JsonError {}

/// Parse JSON while enforcing a maximum input byte length.
///
/// # Errors
/// Returns an error for oversized or malformed input and numbers outside the
/// signed integer/floating-point value model.
pub fn parse(input: &[u8], max_bytes: usize) -> Result<Value, JsonError> {
    if input.len() > max_bytes {
        return Err(JsonError::InputTooLarge { limit: max_bytes });
    }
    let parsed: serde_json::Value =
        serde_json::from_slice(input).map_err(|error| JsonError::Invalid(error.to_string()))?;
    from_json(parsed)
}

/// Serialize a Hertz value as compact JSON with a maximum output size.
///
/// # Errors
/// Returns an error for unsupported values, non-finite floats or oversized output.
pub fn stringify(value: &Value, max_bytes: usize) -> Result<Vec<u8>, JsonError> {
    let json = to_json(value)?;
    let output =
        serde_json::to_vec(&json).map_err(|error| JsonError::Invalid(error.to_string()))?;
    if output.len() > max_bytes {
        return Err(JsonError::OutputTooLarge { limit: max_bytes });
    }
    Ok(output)
}

fn from_json(value: serde_json::Value) -> Result<Value, JsonError> {
    match value {
        serde_json::Value::Null => Ok(Value::None),
        serde_json::Value::Bool(value) => Ok(Value::Bool(value)),
        serde_json::Value::Number(number) => {
            if let Some(value) = number.as_i64() {
                Ok(Value::Int(value))
            } else {
                number
                    .as_f64()
                    .map(Value::Float)
                    .ok_or_else(|| JsonError::Invalid("number is outside supported range".into()))
            }
        }
        serde_json::Value::String(value) => Ok(Value::Str(value)),
        serde_json::Value::Array(values) => values
            .into_iter()
            .map(from_json)
            .collect::<Result<Vec<_>, _>>()
            .map(Value::List),
        serde_json::Value::Object(values) => {
            let mut output = BTreeMap::new();
            for (key, value) in values {
                output.insert(key, from_json(value)?);
            }
            Ok(Value::Dict(output))
        }
    }
}

fn to_json(value: &Value) -> Result<serde_json::Value, JsonError> {
    match value {
        Value::None => Ok(serde_json::Value::Null),
        Value::Bool(value) => Ok(serde_json::Value::Bool(*value)),
        Value::Int(value) => Ok(serde_json::Value::Number((*value).into())),
        Value::Float(value) => serde_json::Number::from_f64(*value)
            .map(serde_json::Value::Number)
            .ok_or(JsonError::Invalid(
                "non-finite float is not valid JSON".into(),
            )),
        Value::Str(value) => Ok(serde_json::Value::String(value.clone())),
        Value::List(values) | Value::Tuple(values) => values
            .iter()
            .map(to_json)
            .collect::<Result<Vec<_>, _>>()
            .map(serde_json::Value::Array),
        Value::Dict(values) => {
            let mut output = serde_json::Map::new();
            for (key, value) in values {
                output.insert(key.clone(), to_json(value)?);
            }
            Ok(serde_json::Value::Object(output))
        }
        Value::Bytes(_) => Err(JsonError::UnsupportedValue("bytes")),
    }
}

#[cfg(test)]
mod tests {
    use super::{JsonError, parse, stringify};
    use crate::Value;
    use std::collections::BTreeMap;

    #[test]
    fn parses_nested_json_scalars_arrays_and_objects() {
        let value = parse(
            r#"{"active":true,"items":[1,"hé",null],"score":2.5}"#.as_bytes(),
            1024,
        )
        .expect("valid JSON");
        let object = value.as_dict().expect("object");
        assert_eq!(object.get("active"), Some(&Value::Bool(true)));
        assert_eq!(
            object
                .get("items")
                .expect("items")
                .as_list()
                .expect("array")
                .len(),
            3
        );
        assert_eq!(object.get("score"), Some(&Value::Float(2.5)));
    }

    #[test]
    fn rejects_malformed_and_oversized_json() {
        assert!(matches!(parse(b"{bad}", 32), Err(JsonError::Invalid(_))));
        assert_eq!(
            parse(b"null ", 4),
            Err(JsonError::InputTooLarge { limit: 4 })
        );
    }

    #[test]
    fn serializes_deterministic_objects_and_round_trips() {
        let mut object = BTreeMap::new();
        object.insert("z".into(), Value::Int(1));
        object.insert("a".into(), Value::Str("quote: \"".into()));
        let value = Value::Dict(object);
        let encoded = stringify(&value, 1024).expect("serialize");
        assert_eq!(encoded, br#"{"a":"quote: \"","z":1}"#);
        assert_eq!(parse(&encoded, 1024), Ok(value));
    }

    #[test]
    fn rejects_unsupported_bytes_non_finite_and_output_overflow() {
        assert_eq!(
            stringify(&Value::Bytes(vec![1]), 32),
            Err(JsonError::UnsupportedValue("bytes"))
        );
        assert!(matches!(
            stringify(&Value::Float(f64::NAN), 32),
            Err(JsonError::Invalid(_))
        ));
        assert_eq!(
            stringify(&Value::Str("large".into()), 2),
            Err(JsonError::OutputTooLarge { limit: 2 })
        );
    }
}
