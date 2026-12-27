//! Rust-native Python-syntax parser adapter for Hertz.
//!
//! The parser is isolated behind this crate so the compiler can replace the
//! upstream grammar implementation with a Hertz-owned parser without changing
//! CLI or semantic-analysis consumers. No Python interpreter is invoked.

/// Summary returned after successfully parsing a source module.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParseSummary {
    /// Number of top-level statements in the module.
    pub top_level_statements: usize,
}

/// Parse a complete Python-style module using the Rust-native grammar frontend.
///
/// Syntax acceptance is intentionally separate from Hertz type checking and
/// native lowering. A successfully parsed program may still be rejected by
/// later compiler stages because its semantics are not implemented yet.
///
/// # Errors
///
/// Returns an error when the source is syntactically invalid or uses syntax
/// newer than the configured Python 3.14 grammar target.
pub fn parse_module_ast(source: &str) -> Result<ruff_python_ast::ModModule, String> {
    let options = ruff_python_parser::ParseOptions::from(ruff_python_parser::Mode::Module)
        .with_target_version(ruff_python_ast::PythonVersion::PY314);
    let parsed = ruff_python_parser::parse(source, options)
        .map_err(|error| format!("syntax error: {error}"))?;
    let parsed = parsed
        .try_into_module()
        .ok_or_else(|| "expected a Python module".to_owned())?;

    if !parsed.unsupported_syntax_errors().is_empty() {
        let diagnostics = parsed
            .unsupported_syntax_errors()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(format!(
            "syntax is outside the configured grammar target: {diagnostics}"
        ));
    }
    Ok(parsed.into_syntax())
}

/// Parse a module and return a lightweight summary.
///
/// # Errors
/// Returns a syntax diagnostic when parsing fails or syntax is outside Python 3.14.
pub fn parse_source(source: &str) -> Result<ParseSummary, String> {
    let module = parse_module_ast(source)?;
    Ok(ParseSummary {
        top_level_statements: module.body.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::parse_source;

    #[test]
    fn parses_python_function_and_annotation_syntax() {
        let source = "def add(a: int, b: int) -> int:\n    return a + b\n";
        let parsed = parse_source(source).expect("source should parse");
        assert_eq!(parsed.top_level_statements, 1);
    }

    #[test]
    fn rejects_invalid_python_syntax() {
        let error = parse_source("def main(:\n    pass\n").expect_err("invalid syntax");
        assert!(error.contains("syntax error"));
    }

    #[test]
    fn parses_modern_python_constructs() {
        let source = r#"
from __future__ import annotations

class Box[T]:
    def __init__(self, value: T) -> None:
        self.value = value

match value:
    case 1:
        result = f"one: {value}"
    case _:
        result = "other"
"#;
        let result = parse_source(source);
        assert!(
            result.is_ok(),
            "modern Python syntax should parse: {result:?}"
        );
    }
}

#[cfg(test)]
mod conformance_fixtures {
    use super::parse_source;

    #[test]
    fn accepts_python_314_syntax_fixture() {
        let source = include_str!("../tests/fixtures/python314_syntax.py");
        let parsed = parse_source(source).expect("Python 3.14 grammar fixture should parse");
        assert!(parsed.top_level_statements >= 10);
    }

    #[test]
    fn rejects_invalid_python_314_syntax_fixture() {
        let error = parse_source("def broken(value: int -> int:\\n    return value\\n")
            .expect_err("malformed syntax must be rejected");
        assert!(error.contains("syntax error"));
    }
}
