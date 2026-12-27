//! Rust-native Python-syntax parser adapter for Hertz.
//!
//! Parsing is intentionally separated from Hertz semantic support. A source
//! file can be valid Python syntax while containing features that a later
//! Hertz compiler stage does not implement.

use ruff_text_size::TextRange;

/// Stable diagnostic codes emitted by the parser adapter.
pub const SYNTAX_ERROR_CODE: &str = "HRT1001";
pub const UNSUPPORTED_GRAMMAR_CODE: &str = "HRT1002";

/// Source location and message for a parser diagnostic.
///
/// Byte offsets are UTF-8 byte offsets into the original source. Line and
/// column values are one-based; columns count Unicode scalar values.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseDiagnostic {
    pub code: &'static str,
    pub message: String,
    pub start_byte: u32,
    pub end_byte: u32,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

/// Summary returned after successfully parsing a source module.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParseSummary {
    /// Number of top-level statements in the module.
    pub top_level_statements: usize,
}

fn line_column(source: &str, byte_offset: u32) -> (usize, usize) {
    let offset = (byte_offset as usize).min(source.len());
    let prefix = &source[..source.floor_char_boundary(offset)];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = prefix
        .rsplit_once('\n')
        .map_or(prefix, |(_, current_line)| current_line)
        .chars()
        .count()
        + 1;
    (line, column)
}

fn diagnostic(
    source: &str,
    code: &'static str,
    message: String,
    range: TextRange,
) -> ParseDiagnostic {
    let start_byte = range.start().to_u32();
    let end_byte = range.end().to_u32();
    let (line, column) = line_column(source, start_byte);
    let (end_line, end_column) = line_column(source, end_byte);

    ParseDiagnostic {
        code,
        message,
        start_byte,
        end_byte,
        line,
        column,
        end_line,
        end_column,
    }
}

/// Parse a complete Python-style module and return structured diagnostics.
///
/// Syntax acceptance is separate from Hertz type checking and native
/// lowering. A successfully parsed program may still be rejected by later
/// compiler stages because its semantics are not implemented yet.
///
/// # Errors
///
/// Returns structured diagnostics when the source is syntactically invalid,
/// uses syntax newer than the configured Python 3.14 grammar target, or does
/// not parse as a module.
pub fn parse_module_ast_with_diagnostics(
    source: &str,
) -> Result<ruff_python_ast::ModModule, Vec<ParseDiagnostic>> {
    let options = ruff_python_parser::ParseOptions::from(ruff_python_parser::Mode::Module)
        .with_target_version(ruff_python_ast::PythonVersion::PY314);
    let parsed = ruff_python_parser::parse(source, options).map_err(|error| {
        vec![diagnostic(
            source,
            SYNTAX_ERROR_CODE,
            error.to_string(),
            error.location,
        )]
    })?;

    let parsed = parsed.try_into_module().ok_or_else(|| {
        vec![diagnostic(
            source,
            SYNTAX_ERROR_CODE,
            "expected a Python module".to_owned(),
            TextRange::default(),
        )]
    })?;

    let unsupported = parsed.unsupported_syntax_errors();
    if !unsupported.is_empty() {
        return Err(unsupported
            .iter()
            .map(|error| {
                diagnostic(
                    source,
                    UNSUPPORTED_GRAMMAR_CODE,
                    error.to_string(),
                    error.range,
                )
            })
            .collect());
    }

    Ok(parsed.into_syntax())
}

/// Parse source and convert parser failures to the shared diagnostic model.
///
/// # Errors
/// Returns source-aware diagnostics when the source is invalid.
pub fn parse_source_diagnostics(
    source: &str,
    source_name: &str,
) -> Result<ParseSummary, Vec<hertz_diagnostics::Diagnostic>> {
    parse_source_with_diagnostics(source).map_err(|items| {
        items
            .into_iter()
            .map(|item| {
                let span = hertz_diagnostics::SourceSpan::new(
                    item.start_byte,
                    item.end_byte,
                    item.line,
                    item.column,
                    item.end_line,
                    item.end_column,
                );
                let message = if item.code == SYNTAX_ERROR_CODE {
                    format!("syntax error: {}", item.message)
                } else {
                    item.message
                };
                hertz_diagnostics::Diagnostic::error(item.code, message).at(source_name, span)
            })
            .collect()
    })
}

/// Backwards-compatible parser API returning a formatted error string.
///
/// New compiler consumers should use `parse_module_ast_with_diagnostics` and
/// preserve all structured fields.
///
/// # Errors
/// Returns a formatted parser diagnostic when the source is invalid.
pub fn parse_module_ast(source: &str) -> Result<ruff_python_ast::ModModule, String> {
    parse_module_ast_with_diagnostics(source).map_err(|diagnostics| {
        diagnostics
            .into_iter()
            .map(|item| {
                let category = if item.code == SYNTAX_ERROR_CODE {
                    "syntax error"
                } else {
                    "unsupported syntax"
                };
                format!(
                    "{category} [{}] at {}:{}: {}",
                    item.code, item.line, item.column, item.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    })
}

/// Parse a module and return a lightweight summary.
///
/// # Errors
/// Returns structured parser diagnostics when the source is invalid.
pub fn parse_source_with_diagnostics(source: &str) -> Result<ParseSummary, Vec<ParseDiagnostic>> {
    let module = parse_module_ast_with_diagnostics(source)?;
    Ok(ParseSummary {
        top_level_statements: module.body.len(),
    })
}

/// Backwards-compatible summary API.
///
/// # Errors
/// Returns a formatted parser diagnostic when the source is invalid.
pub fn parse_source(source: &str) -> Result<ParseSummary, String> {
    parse_source_with_diagnostics(source).map_err(|diagnostics| {
        diagnostics
            .into_iter()
            .map(|item| {
                let category = if item.code == SYNTAX_ERROR_CODE {
                    "syntax error"
                } else {
                    "unsupported syntax"
                };
                format!(
                    "{category} [{}] at {}:{}: {}",
                    item.code, item.line, item.column, item.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    })
}

#[cfg(test)]
mod tests {
    use super::{SYNTAX_ERROR_CODE, parse_source, parse_source_with_diagnostics};

    #[test]
    fn parses_python_function_and_annotation_syntax() {
        let source = "def add(a: int, b: int) -> int:\n    return a + b\n";
        let parsed = parse_source(source).expect("source should parse");
        assert_eq!(parsed.top_level_statements, 1);
    }

    #[test]
    fn rejects_invalid_python_syntax() {
        let error = parse_source("def main(:\n    pass\n").expect_err("invalid syntax");
        assert!(error.contains("syntax error") || error.contains(SYNTAX_ERROR_CODE));
    }

    #[test]
    fn reports_structured_syntax_diagnostic_with_location() {
        let source = "answer = 1\ndef broken(:\n    pass\n";
        let diagnostics =
            parse_source_with_diagnostics(source).expect_err("invalid syntax must fail");

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, SYNTAX_ERROR_CODE);
        assert_eq!(diagnostics[0].line, 2);
        assert!(diagnostics[0].column > 0);
        assert!(diagnostics[0].end_byte >= diagnostics[0].start_byte);
        assert_ne!(diagnostics[0].message, "");
    }

    #[test]
    fn structured_locations_count_unicode_columns_as_characters() {
        let source = "label = 'é'\ndef broken(:\n    pass\n";
        let diagnostics =
            parse_source_with_diagnostics(source).expect_err("invalid syntax must fail");

        assert_eq!(diagnostics[0].line, 2);
        assert!(diagnostics[0].start_byte as usize <= source.len());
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
