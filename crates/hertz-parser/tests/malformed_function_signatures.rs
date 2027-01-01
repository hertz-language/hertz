use hertz_parser::{SYNTAX_ERROR_CODE, parse_source_with_diagnostics};

#[test]
fn rejects_missing_parameter_delimiter_with_source_location() {
    let source = "def broken(a: int b: int) -> int:\n    return a\n";
    let diagnostics = parse_source_with_diagnostics(source, "missing-delimiter.hz")
        .expect_err("missing parameter delimiter must fail");
    assert!(!diagnostics.is_empty());
    assert!(
        diagnostics
            .iter()
            .all(|item| item.code == SYNTAX_ERROR_CODE)
    );
    assert!(diagnostics.iter().any(|item| item.span.line == 1));
}

#[test]
fn rejects_malformed_parameter_annotation_with_source_location() {
    let source = "def broken(value: ) -> int:\n    return 1\n";
    let diagnostics = parse_source_with_diagnostics(source, "bad-annotation.hz")
        .expect_err("empty annotation must fail");
    assert!(!diagnostics.is_empty());
    assert!(
        diagnostics
            .iter()
            .all(|item| item.code == SYNTAX_ERROR_CODE)
    );
    assert!(diagnostics.iter().any(|item| item.span.line == 1));
}

#[test]
fn rejects_missing_function_suite() {
    let source = "def broken() -> int:\n";
    let diagnostics = parse_source_with_diagnostics(source, "missing-suite.hz")
        .expect_err("missing function suite must fail");
    assert!(!diagnostics.is_empty());
    assert!(
        diagnostics
            .iter()
            .all(|item| item.code == SYNTAX_ERROR_CODE)
    );
}
