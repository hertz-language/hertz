//! Shared, source-aware diagnostics for all Hertz compiler stages.
use std::fmt::{self, Write as _};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Severity {
    Error,
    Warning,
    Note,
    Help,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SourceSpan {
    pub start_byte: u32,
    pub end_byte: u32,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

impl SourceSpan {
    #[must_use]
    pub const fn new(
        start_byte: u32,
        end_byte: u32,
        line: usize,
        column: usize,
        end_line: usize,
        end_column: usize,
    ) -> Self {
        Self {
            start_byte,
            end_byte,
            line,
            column,
            end_line,
            end_column,
        }
    }
    #[must_use]
    pub const fn unknown() -> Self {
        Self::new(0, 0, 1, 1, 1, 1)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Label {
    pub span: SourceSpan,
    pub message: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    pub source: Option<String>,
    pub span: Option<SourceSpan>,
    pub labels: Vec<Label>,
    pub notes: Vec<String>,
    pub suggestions: Vec<String>,
}

impl Diagnostic {
    #[must_use]
    pub fn error(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            source: None,
            span: None,
            labels: Vec::new(),
            notes: Vec::new(),
            suggestions: Vec::new(),
        }
    }
    #[must_use]
    pub fn at(mut self, source: impl Into<String>, span: SourceSpan) -> Self {
        self.source = Some(source.into());
        self.span = Some(span);
        self
    }
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }
    #[must_use]
    pub fn suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestions.push(suggestion.into());
        self
    }
    /// Render this diagnostic with a source excerpt and a tab-aware caret.
    /// Columns in `SourceSpan` are Unicode-scalar based and one-indexed.
    #[must_use]
    pub fn render_with_source(&self, source_text: &str) -> String {
        let mut rendered = self.to_string();
        let Some(span) = self.span else {
            return rendered;
        };
        let Some(source_line) = source_text.lines().nth(span.line.saturating_sub(1)) else {
            return rendered;
        };
        let expanded = expand_tabs(source_line, 4);
        let prefix = source_line
            .chars()
            .take(span.column.saturating_sub(1))
            .collect::<String>();
        let caret_column = expand_tabs(&prefix, 4).chars().count();
        let width = if span.end_line == span.line {
            span.end_column.saturating_sub(span.column).max(1)
        } else {
            source_line
                .chars()
                .count()
                .saturating_sub(span.column.saturating_sub(1))
                .max(1)
        };
        let _ = write!(
            rendered,
            "\n  |\n{:>3} | {}\n  | {}{}",
            span.line,
            expanded,
            " ".repeat(caret_column),
            "^".repeat(width)
        );
        for label in &self.labels {
            let _ = write!(
                rendered,
                "\n  = {}:{}:{}: {}",
                label.span.line, label.span.column, label.span.end_column, label.message
            );
        }
        rendered
    }

    /// Serialize the diagnostic as stable machine-readable JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let source = self
            .source
            .as_deref()
            .map_or("null".to_owned(), json_string);
        let span = self.span.map_or("null".to_owned(), |value| format!(
            "{{\"start_byte\":{},\"end_byte\":{},\"line\":{},\"column\":{},\"end_line\":{},\"end_column\":{}}}",
            value.start_byte, value.end_byte, value.line, value.column, value.end_line, value.end_column
        ));
        let labels = self.labels.iter().map(|label| format!(
            "{{\"span\":{{\"start_byte\":{},\"end_byte\":{},\"line\":{},\"column\":{},\"end_line\":{},\"end_column\":{}}},\"message\":{}}}",
            label.span.start_byte, label.span.end_byte, label.span.line, label.span.column,
            label.span.end_line, label.span.end_column, json_string(&label.message)
        )).collect::<Vec<_>>().join(",");
        let notes = json_string_array(&self.notes);
        let suggestions = json_string_array(&self.suggestions);
        format!(
            "{{\"code\":{},\"severity\":{},\"message\":{},\"source\":{},\"span\":{},\"labels\":[{}],\"notes\":[{}],\"suggestions\":[{}]}}",
            json_string(self.code),
            json_string(&format!("{:?}", self.severity).to_lowercase()),
            json_string(&self.message),
            source,
            span,
            labels,
            notes,
            suggestions
        )
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let (Some(source), Some(span)) = (&self.source, self.span) {
            write!(
                f,
                "{source}:{}:{}: {:?}[{}]: {}",
                span.line, span.column, self.severity, self.code, self.message
            )?;
        } else {
            write!(f, "{:?}[{}]: {}", self.severity, self.code, self.message)?;
        }
        for note in &self.notes {
            write!(f, "\n  note: {note}")?;
        }
        for suggestion in &self.suggestions {
            write!(f, "\n  help: {suggestion}")?;
        }
        Ok(())
    }
}

fn expand_tabs(value: &str, tab_width: usize) -> String {
    let mut output = String::new();
    let mut column = 0;
    for character in value.chars() {
        if character == '\t' {
            let spaces = tab_width - (column % tab_width);
            output.push_str(&" ".repeat(spaces));
            column += spaces;
        } else {
            output.push(character);
            column += 1;
        }
    }
    output
}

fn json_string(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '\"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{001f}' => {
                let _ = write!(output, "\\u{:04x}", u32::from(character));
            }
            character => output.push(character),
        }
    }
    output.push('\"');
    output
}

fn json_string_array(values: &[String]) -> String {
    values
        .iter()
        .map(|value| json_string(value))
        .collect::<Vec<_>>()
        .join(",")
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DiagnosticSet {
    diagnostics: Vec<Diagnostic>,
}
impl DiagnosticSet {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push(&mut self, diagnostic: Diagnostic) {
        if !self.diagnostics.contains(&diagnostic) {
            self.diagnostics.push(diagnostic);
        }
    }
    #[must_use]
    pub fn as_slice(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
    #[must_use]
    pub fn into_vec(self) -> Vec<Diagnostic> {
        self.diagnostics
    }
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|item| item.severity == Severity::Error)
    }
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_unicode_and_tab_aware_source_carets() {
        let source = "\tπ = missing\n";
        let diagnostic = Diagnostic::error("HRT2001", "unknown name")
            .at("sample.hz", SourceSpan::new(5, 12, 1, 6, 1, 13));
        let rendered = diagnostic.render_with_source(source);
        assert!(rendered.contains("1 |     π = missing"));
        assert!(rendered.contains("        ^^^^^^^"));
    }

    #[test]
    fn emits_valid_json_with_escaped_control_characters() {
        let diagnostic = Diagnostic::error("HRT2001", "unknown \"name\"\n")
            .at("sample\t.hz", SourceSpan::new(0, 1, 1, 1, 1, 2))
            .note("line\nbreak")
            .suggestion("use \\name");
        let json = diagnostic.to_json();
        assert!(json.starts_with("{\"code\":\"HRT2001\""));
        assert!(json.contains("\"message\":\"unknown \\\"name\\\"\\n\""));
        assert!(json.contains("\"source\":\"sample\\t.hz\""));
        assert!(json.contains("\"notes\":[\"line\\nbreak\"]"));
        assert!(json.ends_with("\"suggestions\":[\"use \\\\name\"]}"));
    }

    #[test]
    fn diagnostic_set_suppresses_exact_duplicates() {
        let diagnostic = Diagnostic::error("HRT2001", "unknown name");
        let mut diagnostics = DiagnosticSet::new();
        diagnostics.push(diagnostic.clone());
        diagnostics.push(diagnostic);
        assert_eq!(diagnostics.as_slice().len(), 1);
        assert!(diagnostics.has_errors());
    }

    #[test]
    fn help_is_a_supported_diagnostic_severity() {
        let diagnostic = Diagnostic {
            code: "HRT9001",
            severity: Severity::Help,
            message: "try this form".into(),
            source: None,
            span: None,
            labels: Vec::new(),
            notes: Vec::new(),
            suggestions: Vec::new(),
        };
        assert!(diagnostic.to_json().contains("\"severity\":\"help\""));
    }

    #[test]
    fn formats_a_source_aware_diagnostic() {
        let diagnostic = Diagnostic::error("HRT2001", "unknown name 'x'")
            .at("sample.hz", SourceSpan::new(4, 5, 2, 3, 2, 4))
            .note("name resolution is static")
            .suggestion("declare x before use");
        let rendered = diagnostic.to_string();
        assert!(rendered.contains("sample.hz:2:3"));
        assert!(rendered.contains("HRT2001"));
        assert!(rendered.contains("help: declare x before use"));
    }
}
