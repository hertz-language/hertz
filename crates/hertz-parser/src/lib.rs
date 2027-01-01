//! Hertz-owned parser for the selected Python-style source profile.
//!
//! The lexer, AST and parser are implemented in Rust in this crate. Hertz
//! intentionally supports a selected typed-language grammar profile rather
//! than all Python grammar productions or Python runtime semantics.

pub mod ast;
pub mod lexer;
pub mod parser;

pub const SYNTAX_ERROR_CODE: &str = "HRT1001";
pub const UNSUPPORTED_GRAMMAR_CODE: &str = "HRT1002";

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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParseSummary {
    pub top_level_statements: usize,
}

fn line_column(source: &str, byte_offset: u32) -> (usize, usize) {
    let offset = (byte_offset as usize).min(source.len());
    let boundary = (0..=offset)
        .rev()
        .find(|index| source.is_char_boundary(*index))
        .unwrap_or(0);
    let prefix = &source[..boundary];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = prefix
        .rsplit_once('\n')
        .map_or(prefix, |(_, current)| current)
        .chars()
        .count()
        + 1;
    (line, column)
}

/// Parse source into the Hertz-owned AST for the selected syntax profile.
///
/// # Errors
/// Returns structured diagnostics for lexical or syntactic errors.
pub fn parse_module_ast_with_diagnostics(
    source: &str,
) -> Result<ast::Module, Vec<ParseDiagnostic>> {
    parser::parse_module(source).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| {
                let (end_line, end_column) = line_column(source, error.span.end);
                ParseDiagnostic {
                    code: SYNTAX_ERROR_CODE,
                    message: error.message,
                    start_byte: error.span.start,
                    end_byte: error.span.end,
                    line: error.line,
                    column: error.column,
                    end_line,
                    end_column,
                }
            })
            .collect()
    })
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
                hertz_diagnostics::Diagnostic::error(
                    item.code,
                    format!("syntax error: {}", item.message),
                )
                .at(source_name, span)
            })
            .collect()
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
                format!(
                    "syntax error [{}] at {}:{}: {}",
                    item.code, item.line, item.column, item.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    })
}

#[cfg(test)]
mod tests {
    use super::{
        SYNTAX_ERROR_CODE, ast::Stmt, parse_module_ast_with_diagnostics, parse_source,
        parse_source_with_diagnostics,
    };

    #[test]
    fn parses_supported_typed_function_and_control_flow_syntax() {
        let source = "def add(a: int, b: int) -> int:\n    total = a + b\n    if total > 0:\n        return total\n    else:\n        return 0\n";
        let module = parse_module_ast_with_diagnostics(source).expect("source should parse");
        assert_eq!(module.body.len(), 1);
        assert!(matches!(module.body[0], Stmt::FunctionDef(_)));
    }

    #[test]
    fn rejects_syntax_outside_the_selected_profile() {
        let error = parse_source("def main(:\n    pass\n").expect_err("invalid syntax");
        assert!(error.contains("syntax error") || error.contains(SYNTAX_ERROR_CODE));
    }

    #[test]
    fn rejects_missing_function_parameter_delimiter() {
        let source = "def broken(a: int b: int) -> int:\\n    return a\\n";
        let diagnostics = parse_source_with_diagnostics(source)
            .expect_err("missing comma between parameters must be rejected");
        assert!(!diagnostics.is_empty());
        assert!(diagnostics.iter().all(|item| item.code == SYNTAX_ERROR_CODE));
        assert!(diagnostics.iter().any(|item| item.line == 1));
    }

    #[test]
    fn rejects_malformed_function_annotation() {
        let source = "def broken(value: ) -> int:\\n    return 1\\n";
        let diagnostics = parse_source_with_diagnostics(source)
            .expect_err("missing annotation type must be rejected");
        assert!(!diagnostics.is_empty());
        assert!(diagnostics.iter().all(|item| item.code == SYNTAX_ERROR_CODE));
        assert!(diagnostics.iter().any(|item| item.line == 1));
    }

    #[test]
    fn rejects_function_without_suite_after_colon() {
        let source = "def broken() -> int:\\n";
        let diagnostics = parse_source_with_diagnostics(source)
            .expect_err("missing function suite must be rejected");
        assert!(!diagnostics.is_empty());
        assert!(diagnostics.iter().all(|item| item.code == SYNTAX_ERROR_CODE));
    }

    #[test]
    fn reports_structured_syntax_diagnostic_with_location() {
        let source = "answer = 1\ndef broken(:\n    pass\n";
        let diagnostics =
            parse_source_with_diagnostics(source).expect_err("invalid syntax must fail");
        eprintln!("parser diagnostics: {diagnostics:?}");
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
    fn parses_supported_class_and_decorator_syntax() {
        let source = "@register\nclass Counter:\n    def increment(self, amount: int) -> int:\n        return amount + 1\n";
        let result = parse_source(source);
        assert!(
            result.is_ok(),
            "selected Python-style syntax should parse: {result:?}"
        );
    }

    #[test]
    fn parses_checked_in_hertz_profile_fixture() {
        let source = include_str!("../tests/fixtures/hertz_profile_syntax.py");
        let parsed = parse_source(source).expect("Hertz profile fixture should parse");
        assert!(parsed.top_level_statements >= 2);
    }
}
