//! Hertz's backend-independent static type algebra.

use std::fmt;

/// A statically known Hertz type. There is deliberately no implicit dynamic type.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Type {
    None,
    Bool,
    Int,
    Float,
    Str,
    Bytes,
    List(Box<Self>),
    Set(Box<Self>),
    Dict(Box<Self>, Box<Self>),
    Tuple(Vec<Self>),
    Optional(Box<Self>),
    Union(Vec<Self>),
    Function {
        parameters: Vec<Self>,
        returns: Box<Self>,
    },
    Named(String),
    /// Error is a recovery type used after a diagnostic to avoid cascades.
    Error,
}

impl Type {
    /// Resolve a supported built-in annotation name.
    #[must_use]
    pub fn from_builtin_name(name: &str) -> Option<Self> {
        match name {
            "None" => Some(Self::None),
            "bool" => Some(Self::Bool),
            "int" => Some(Self::Int),
            "float" => Some(Self::Float),
            "str" => Some(Self::Str),
            "bytes" => Some(Self::Bytes),
            _ => None,
        }
    }

    /// Returns true when this type can be used as a Hertz condition.
    #[must_use]
    pub const fn is_condition(&self) -> bool {
        matches!(self, Self::Bool | Self::Error)
    }

    /// Find the least common representable type for two values.
    ///
    /// This is intentionally conservative: Hertz does not silently widen
    /// integers to floats or infer an unbounded dynamic type.
    #[must_use]
    pub fn common_type(left: &Self, right: &Self) -> Option<Self> {
        if left == right {
            return Some(left.clone());
        }
        match (left, right) {
            (Self::Error, other) | (other, Self::Error) => Some(other.clone()),
            (Self::None, other) | (other, Self::None) => {
                Some(Self::Optional(Box::new(other.clone())))
            }
            (Self::Optional(inner), other) | (other, Self::Optional(inner))
                if inner.as_ref() == other =>
            {
                Some(Self::Optional(inner.clone()))
            }
            (Self::Union(items), other) | (other, Self::Union(items)) if items.contains(other) => {
                Some(Self::Union(items.clone()))
            }
            _ => None,
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => f.write_str("None"),
            Self::Bool => f.write_str("bool"),
            Self::Int => f.write_str("int"),
            Self::Float => f.write_str("float"),
            Self::Str => f.write_str("str"),
            Self::Bytes => f.write_str("bytes"),
            Self::List(item) => write!(f, "list[{item}]"),
            Self::Set(item) => write!(f, "set[{item}]"),
            Self::Dict(key, value) => write!(f, "dict[{key}, {value}]"),
            Self::Tuple(items) => write!(
                f,
                "tuple[{}]",
                items
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Optional(inner) => write!(f, "{inner} | None"),
            Self::Union(items) => f.write_str(
                &items
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" | "),
            ),
            Self::Function {
                parameters,
                returns,
            } => write!(
                f,
                "Callable[[{}], {returns}]",
                parameters
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Named(name) => f.write_str(name),
            Self::Error => f.write_str("<error>"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Type;

    #[test]
    fn common_type_is_conservative_and_optional_aware() {
        assert_eq!(Type::common_type(&Type::Int, &Type::Int), Some(Type::Int));
        assert_eq!(Type::common_type(&Type::Int, &Type::Float), None);
        assert_eq!(
            Type::common_type(&Type::Int, &Type::None),
            Some(Type::Optional(Box::new(Type::Int)))
        );
    }

    #[test]
    fn builtin_names_are_explicit() {
        assert_eq!(Type::from_builtin_name("int"), Some(Type::Int));
        assert_eq!(Type::from_builtin_name("Any"), None);
    }
}
