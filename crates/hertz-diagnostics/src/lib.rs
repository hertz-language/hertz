//! Shared, source-aware diagnostics for all Hertz compiler stages.
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Severity {
    Error,
    Warning,
    Note,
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
        self.diagnostics.push(diagnostic);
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
