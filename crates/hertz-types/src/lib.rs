//! Hertz's backend-independent static type algebra.

use std::fmt;

/// A Hertz type. Any is an explicit opt-in to dynamic type checking; it is never inferred.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Type {
    None,
    Bool,
    Int,
    Float,
    Str,
    Bytes,
    /// Safe top type; does not disable static checking.
    Object,
    /// Explicit dynamic escape hatch. Never introduced by inference.
    Any,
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
            "object" => Some(Self::Object),
            "Any" => Some(Self::Any),
            _ => None,
        }
    }

    /// Returns true when this type can be used as a Hertz condition.
    #[must_use]
    pub const fn is_condition(&self) -> bool {
        matches!(self, Self::Bool | Self::Error)
    }

    /// Whether a value of actual may be used where self is expected.
    ///
    /// Any is deliberately permissive in both directions, matching the
    /// explicit escape-hatch behavior of Python typing.Any / TypeScript any.
    /// This does not imply that every backend can represent dynamic values.
    #[must_use]
    pub fn accepts(&self, actual: &Self) -> bool {
        self == actual
            || matches!(self, Self::Any)
            || matches!(actual, Self::Any)
            || matches!(self, Self::Object)
            || *actual == Self::Error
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
        if matches!(left, Self::Any) || matches!(right, Self::Any) {
            return Some(Self::Any);
        }
        if matches!(left, Self::Object) || matches!(right, Self::Object) {
            return Some(Self::Object);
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
            Self::Object => f.write_str("object"),
            Self::Any => f.write_str("Any"),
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
    fn any_is_explicit_and_assignable_in_both_directions() {
        assert!(Type::Int.accepts(&Type::Any));
        assert!(Type::Any.accepts(&Type::Str));
        assert!(!Type::Int.accepts(&Type::Float));
        assert_eq!(Type::common_type(&Type::Int, &Type::Any), Some(Type::Any));
        assert!(Type::Object.accepts(&Type::Int));
        assert!(!Type::Int.accepts(&Type::Object));
        assert_eq!(Type::common_type(&Type::Int, &Type::Str), None);
        assert_eq!(
            Type::common_type(&Type::Int, &Type::Object),
            Some(Type::Object)
        );
    }

    #[test]
    fn builtin_names_are_explicit() {
        assert_eq!(Type::from_builtin_name("int"), Some(Type::Int));
        assert_eq!(Type::from_builtin_name("Any"), Some(Type::Any));
        assert_eq!(Type::from_builtin_name("object"), Some(Type::Object));
    }
}
