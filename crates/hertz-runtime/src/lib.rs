//! Initial ownership-oriented Hertz runtime value layer.
//!
//! Values are Rust-owned and deliberately do not implement Clone: moving a
//! non-Copy Hertz value transfers ownership. Borrowed inspection uses & and
//! mutation uses &mut. This is an internal Rust API, not yet the stable
//! generated-code ABI; that boundary must be frozen separately.

pub mod http;
pub mod network;

use std::collections::BTreeMap;
use std::fmt;

/// Runtime value representation for the currently specified scalar and
/// collection foundation. Integer semantics are signed 64-bit in this
/// implementation; arbitrary-precision integers remain a separate milestone.
#[derive(Debug, PartialEq)]
pub enum Value {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Bytes(Vec<u8>),
    List(Vec<Value>),
    Tuple(Vec<Value>),
    /// The initial dictionary subset uses string keys. General hashable keys
    /// require the language's hash/equality contract and are intentionally not
    /// exposed until that contract is implemented.
    Dict(BTreeMap<String, Value>),
}

impl Value {
    #[must_use]
    pub const fn type_name(&self) -> &'static str {
        match self {
            Self::None => "NoneType",
            Self::Bool(_) => "bool",
            Self::Int(_) => "int",
            Self::Float(_) => "float",
            Self::Str(_) => "str",
            Self::Bytes(_) => "bytes",
            Self::List(_) => "list",
            Self::Tuple(_) => "tuple",
            Self::Dict(_) => "dict",
        }
    }

    #[must_use]
    pub fn truthy(&self) -> bool {
        match self {
            Self::None => false,
            Self::Bool(value) => *value,
            Self::Int(value) => *value != 0,
            Self::Float(value) => *value != 0.0,
            Self::Str(value) => !value.is_empty(),
            Self::Bytes(value) => !value.is_empty(),
            Self::List(value) | Self::Tuple(value) => !value.is_empty(),
            Self::Dict(value) => !value.is_empty(),
        }
    }

    #[must_use]
    pub fn repr(&self) -> String {
        match self {
            Self::None => "None".to_owned(),
            Self::Bool(true) => "True".to_owned(),
            Self::Bool(false) => "False".to_owned(),
            Self::Int(value) => value.to_string(),
            Self::Float(value) => format_float(*value),
            Self::Str(value) => format!("{value:?}"),
            Self::Bytes(value) => format_bytes(value),
            Self::List(values) => format_sequence(values, '[', ']'),
            Self::Tuple(values) => {
                let mut rendered = format_sequence(values, '(', ')');
                if values.len() == 1 {
                    rendered.insert(rendered.len() - 1, ',');
                }
                rendered
            }
            Self::Dict(values) => {
                let entries = values
                    .iter()
                    .map(|(key, value)| format!("{key:?}: {}", value.repr()))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{{{entries}}}")
            }
        }
    }

    #[must_use]
    pub fn str_value(&self) -> String {
        match self {
            Self::Str(value) => value.clone(),
            _ => self.repr(),
        }
    }

    /// # Errors
    /// Returns a type error when this value is not a list.
    pub fn as_list(&self) -> Result<&[Value], RuntimeError> {
        match self {
            Self::List(values) => Ok(values),
            other => Err(RuntimeError::type_error("list", other.type_name())),
        }
    }

    /// # Errors
    /// Returns a type error when this value is not a list.
    pub fn as_list_mut(&mut self) -> Result<&mut Vec<Value>, RuntimeError> {
        match self {
            Self::List(values) => Ok(values),
            other => Err(RuntimeError::type_error("list", other.type_name())),
        }
    }

    /// # Errors
    /// Returns a type error when this value is not a list.
    pub fn into_list(self) -> Result<Vec<Value>, RuntimeError> {
        match self {
            Self::List(values) => Ok(values),
            other => Err(RuntimeError::type_error("list", other.type_name())),
        }
    }

    /// # Errors
    /// Returns a type error when this value is not a dictionary.
    pub fn as_dict(&self) -> Result<&BTreeMap<String, Value>, RuntimeError> {
        match self {
            Self::Dict(values) => Ok(values),
            other => Err(RuntimeError::type_error("dict", other.type_name())),
        }
    }

    /// # Errors
    /// Returns a type error when this value is not a dictionary.
    pub fn as_dict_mut(&mut self) -> Result<&mut BTreeMap<String, Value>, RuntimeError> {
        match self {
            Self::Dict(values) => Ok(values),
            other => Err(RuntimeError::type_error("dict", other.type_name())),
        }
    }

    /// # Errors
    /// Returns a type error when this value is not a string.
    pub fn into_string(self) -> Result<String, RuntimeError> {
        match self {
            Self::Str(value) => Ok(value),
            other => Err(RuntimeError::type_error("str", other.type_name())),
        }
    }

    /// # Errors
    /// Returns a type error when this value is not bytes.
    pub fn into_bytes(self) -> Result<Vec<u8>, RuntimeError> {
        match self {
            Self::Bytes(value) => Ok(value),
            other => Err(RuntimeError::type_error("bytes", other.type_name())),
        }
    }

    /// Add two owned values, consuming both operands.
    /// # Errors
    /// Returns a type error for unsupported operand combinations or overflow for integers.
    pub fn add_owned(self, rhs: Self) -> Result<Self, RuntimeError> {
        match (self, rhs) {
            (Self::Int(left), Self::Int(right)) => left
                .checked_add(right)
                .map(Self::Int)
                .ok_or(RuntimeError::OverflowError),
            (Self::Float(left), Self::Float(right)) => Ok(Self::Float(left + right)),
            (Self::Str(mut left), Self::Str(right)) => {
                left.push_str(&right);
                Ok(Self::Str(left))
            }
            (Self::List(mut left), Self::List(mut right)) => {
                left.append(&mut right);
                Ok(Self::List(left))
            }
            (left, right) => Err(RuntimeError::unsupported_binary(
                "addition",
                left.type_name(),
                right.type_name(),
            )),
        }
    }

    /// # Errors
    /// Returns a type error for non-lists or an index error for out-of-range indices.
    pub fn list_get(&self, index: i64) -> Result<&Value, RuntimeError> {
        let values = self.as_list()?;
        let normalized = normalize_index(index, values.len())?;
        Ok(&values[normalized])
    }

    /// # Errors
    /// Returns a type error for non-lists or an index error for out-of-range indices.
    pub fn list_get_mut(&mut self, index: i64) -> Result<&mut Value, RuntimeError> {
        let values = self.as_list_mut()?;
        let normalized = normalize_index(index, values.len())?;
        Ok(&mut values[normalized])
    }

    /// # Errors
    /// Returns a type error for non-strings or an index error for out-of-range indices.
    pub fn string_get(&self, index: i64) -> Result<char, RuntimeError> {
        let Self::Str(value) = self else {
            return Err(RuntimeError::type_error("str", self.type_name()));
        };
        let chars = value.chars().collect::<Vec<_>>();
        let normalized = normalize_index(index, chars.len())?;
        Ok(chars[normalized])
    }

    /// # Errors
    /// Returns a type error for non-bytes or an index error for out-of-range indices.
    pub fn bytes_get(&self, index: i64) -> Result<u8, RuntimeError> {
        let Self::Bytes(value) = self else {
            return Err(RuntimeError::type_error("bytes", self.type_name()));
        };
        let normalized = normalize_index(index, value.len())?;
        Ok(value[normalized])
    }
}

fn normalize_index(index: i64, length: usize) -> Result<usize, RuntimeError> {
    let length_i64 = i64::try_from(length).map_err(|_| RuntimeError::OverflowError)?;
    let normalized = if index < 0 {
        length_i64
            .checked_add(index)
            .ok_or(RuntimeError::OverflowError)?
    } else {
        index
    };
    if normalized < 0 || normalized >= length_i64 {
        return Err(RuntimeError::IndexError);
    }
    usize::try_from(normalized).map_err(|_| RuntimeError::IndexError)
}

fn format_sequence(values: &[Value], open: char, close: char) -> String {
    let body = values
        .iter()
        .map(Value::repr)
        .collect::<Vec<_>>()
        .join(", ");
    format!("{open}{body}{close}")
}

fn format_float(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 {
        format!("{value:.1}")
    } else {
        value.to_string()
    }
}

fn format_bytes(bytes: &[u8]) -> String {
    let body = bytes
        .iter()
        .map(|byte| match byte {
            b'\\' => "\\\\".to_owned(),
            b'\'' => "\\'".to_owned(),
            0x20..=0x7e => char::from(*byte).to_string(),
            _ => format!("\\x{byte:02x}"),
        })
        .collect::<String>();
    format!("b'{body}'")
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeError {
    TypeError(String),
    ValueError(String),
    OverflowError,
    IndexError,
    KeyError(String),
}

impl RuntimeError {
    fn type_error(expected: &str, actual: &str) -> Self {
        Self::TypeError(format!("expected {expected}, got {actual}"))
    }

    fn unsupported_binary(operator: &str, left: &str, right: &str) -> Self {
        Self::TypeError(format!(
            "unsupported operand types for {operator}: {left} and {right}"
        ))
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TypeError(message) | Self::ValueError(message) => f.write_str(message),
            Self::OverflowError => f.write_str("integer overflow"),
            Self::IndexError => f.write_str("index out of range"),
            Self::KeyError(key) => write!(f, "missing key: {key:?}"),
        }
    }
}

impl std::error::Error for RuntimeError {}

#[cfg(test)]
mod tests {
    use super::{RuntimeError, Value};
    use std::collections::BTreeMap;

    #[test]
    fn scalar_truthiness_matches_empty_and_zero_rules() {
        assert!(!Value::None.truthy());
        assert!(!Value::Bool(false).truthy());
        assert!(!Value::Int(0).truthy());
        assert!(!Value::Float(0.0).truthy());
        assert!(!Value::Str(String::new()).truthy());
        assert!(!Value::Bytes(Vec::new()).truthy());
        assert!(Value::Int(1).truthy());
        assert!(Value::Str("hertz".into()).truthy());
    }

    #[test]
    fn representations_are_stable_for_initial_value_subset() {
        assert_eq!(Value::Bool(true).repr(), "True");
        assert_eq!(Value::Str("hertz".into()).repr(), "\"hertz\"");
        assert_eq!(Value::Tuple(vec![Value::Int(1)]).repr(), "(1,)");
        assert_eq!(Value::Float(2.0).repr(), "2.0");
    }

    #[test]
    fn addition_consumes_owned_values() {
        assert_eq!(
            Value::Str("hello ".into()).add_owned(Value::Str("hertz".into())),
            Ok(Value::Str("hello hertz".into()))
        );
        assert_eq!(
            Value::Int(i64::MAX).add_owned(Value::Int(1)),
            Err(RuntimeError::OverflowError)
        );
    }

    #[test]
    fn list_access_supports_negative_indices_and_ownership_transfer() {
        let values = Value::List(vec![Value::Int(10), Value::Int(20)]);
        assert_eq!(values.list_get(-1), Ok(&Value::Int(20)));
        assert_eq!(values.list_get(2), Err(RuntimeError::IndexError));
        assert_eq!(Value::Str("hé".into()).string_get(-1), Ok('é'));
        assert_eq!(Value::Bytes(vec![1, 2]).bytes_get(0), Ok(1));
    }

    #[test]
    fn list_mutation_requires_exclusive_borrow() {
        let mut values = Value::List(vec![Value::Int(1)]);
        values.as_list_mut().expect("list").push(Value::Int(2));
        assert_eq!(values.as_list().expect("list").len(), 2);
    }

    #[test]
    fn dictionaries_are_deterministic_and_borrowable() {
        let mut map = BTreeMap::new();
        map.insert("answer".to_owned(), Value::Int(42));
        let value = Value::Dict(map);
        assert_eq!(
            value.as_dict().expect("dict").get("answer"),
            Some(&Value::Int(42))
        );
        assert_eq!(value.repr(), "{\"answer\": 42}");
    }
}
