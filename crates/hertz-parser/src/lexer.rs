//! Hertz-owned Python-compatible lexical frontend.
//!
//! This lexer is implemented entirely in Rust. It preserves UTF-8 byte spans,
//! emits Python indentation tokens, and keeps comments as explicit trivia.
//! Grammar acceptance remains a separate parser responsibility.

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct TextSpan {
    pub start: u32,
    pub end: u32,
}

impl TextSpan {
    #[must_use]
    pub const fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TokenKind {
    Name,
    Number,
    String,
    Bytes,
    FString,
    TemplateString,
    Operator,
    Newline,
    Indent,
    Dedent,
    Comment,
    EndOfFile,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String,
    pub span: TextSpan,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LexError {
    pub message: String,
    pub span: TextSpan,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug)]
struct IndentLevel {
    visual: usize,
    alternate: usize,
}

#[derive(Clone, Copy, Debug)]
struct Delimiter {
    value: char,
    offset: usize,
    line: usize,
    column: usize,
}

const OPERATORS: &[&str] = &[
    "**=", "//=", ">>=", "<<=", "...", "->", ":=", "+=", "-=", "*=", "/=", "%=", "@=", "&=", "|=",
    "^=", "==", "!=", "<=", ">=", "<<", ">>", "**", "//", "+", "-", "*", "/", "%", "@", "&", "|",
    "^", "~", "<", ">", "=", ":", ",", ".", ";", "(", ")", "[", "]", "{", "}",
];

/// Tokenize Python-style source into a lossless-enough token stream.
///
/// The function never invokes Python or another interpreter. It is suitable
/// for the compiler frontend and for standalone Rust unit tests.
///
/// # Errors
/// Returns one or more lexical diagnostics for malformed strings, invalid
/// characters, unmatched delimiters, or inconsistent indentation.
pub fn lex(source: &str) -> Result<Vec<Token>, Vec<LexError>> {
    Lexer::new(source).run()
}

struct Lexer<'a> {
    source: &'a str,
    offset: usize,
    line: usize,
    column: usize,
    at_line_start: bool,
    delimiters: Vec<Delimiter>,
    indents: Vec<IndentLevel>,
    tokens: Vec<Token>,
    errors: Vec<LexError>,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            offset: 0,
            line: 1,
            column: 1,
            at_line_start: true,
            delimiters: Vec::new(),
            indents: vec![IndentLevel {
                visual: 0,
                alternate: 0,
            }],
            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }

    fn run(mut self) -> Result<Vec<Token>, Vec<LexError>> {
        while self.offset < self.source.len() {
            if self.at_line_start && self.delimiters.is_empty() {
                self.scan_indentation();
            }

            let Some(ch) = self.peek_char() else { break };
            match ch {
                ' ' | '\t' | '\u{000c}' => {
                    self.advance_char();
                }
                '\r' => {
                    let start = self.offset;
                    let line = self.line;
                    let column = self.column;
                    self.advance_char();
                    if self.peek_char() == Some('\n') {
                        self.advance_char();
                    }
                    if self.delimiters.is_empty() {
                        self.push(TokenKind::Newline, start, line, column);
                        self.at_line_start = true;
                    }
                }
                '\n' => {
                    let start = self.offset;
                    let line = self.line;
                    let column = self.column;
                    self.advance_char();
                    if self.delimiters.is_empty() {
                        self.push(TokenKind::Newline, start, line, column);
                        self.at_line_start = true;
                    }
                }
                '#' => self.scan_comment(),
                '\\' => self.scan_line_continuation(),
                '\'' | '"' => self.scan_string(None),
                c if c.is_ascii_digit()
                    || (c == '.' && self.peek_next_char().is_some_and(|n| n.is_ascii_digit())) =>
                {
                    self.scan_number();
                }
                c if is_identifier_start(c) => self.scan_name_or_prefixed_string(),
                _ => self.scan_operator(),
            }
        }

        if self.offset == self.source.len() {
            if let Some(opening) = self.delimiters.last() {
                self.error_at(
                    &format!("unclosed delimiter '{}'", opening.value),
                    opening.offset,
                    opening.offset + 1,
                    opening.line,
                    opening.column,
                );
            }
            if !self
                .tokens
                .last()
                .is_some_and(|token| token.kind == TokenKind::Newline)
            {
                let start = self.offset;
                self.tokens.push(Token {
                    kind: TokenKind::Newline,
                    text: String::new(),
                    span: TextSpan::new(byte_offset(start), byte_offset(start)),
                    line: self.line,
                    column: self.column,
                });
            }
            while self.indents.len() > 1 {
                self.indents.pop();
                self.tokens.push(Token {
                    kind: TokenKind::Dedent,
                    text: String::new(),
                    span: TextSpan::new(byte_offset(self.offset), byte_offset(self.offset)),
                    line: self.line,
                    column: self.column,
                });
            }
            self.tokens.push(Token {
                kind: TokenKind::EndOfFile,
                text: String::new(),
                span: TextSpan::new(byte_offset(self.offset), byte_offset(self.offset)),
                line: self.line,
                column: self.column,
            });
        }

        if self.errors.is_empty() {
            Ok(self.tokens)
        } else {
            Err(self.errors)
        }
    }

    fn scan_indentation(&mut self) {
        let start = self.offset;
        let line = self.line;
        let column = self.column;
        let mut visual = 0usize;
        let mut alternate = 0usize;
        while let Some(ch) = self.peek_char() {
            match ch {
                ' ' => {
                    visual += 1;
                    alternate += 1;
                    self.advance_char();
                }
                '\t' => {
                    visual = (visual / 8 + 1) * 8;
                    alternate += 1;
                    self.advance_char();
                }
                '\u{000c}' => {
                    visual = 0;
                    alternate = 0;
                    self.advance_char();
                }
                _ => break,
            }
        }

        match self.peek_char() {
            None | Some('\n' | '\r' | '#') => {
                self.at_line_start = false;
                return;
            }
            _ => {}
        }
        self.at_line_start = false;
        let current = self
            .indents
            .last()
            .expect("base indentation exists")
            .clone();
        if visual > current.visual {
            self.indents.push(IndentLevel { visual, alternate });
            self.tokens.push(Token {
                kind: TokenKind::Indent,
                text: self.source[start..self.offset].to_owned(),
                span: TextSpan::new(byte_offset(start), byte_offset(self.offset)),
                line,
                column,
            });
        } else if visual < current.visual {
            while self
                .indents
                .last()
                .is_some_and(|level| visual < level.visual)
            {
                self.indents.pop();
                self.tokens.push(Token {
                    kind: TokenKind::Dedent,
                    text: String::new(),
                    span: TextSpan::new(byte_offset(start), byte_offset(self.offset)),
                    line,
                    column,
                });
            }
            let target = self.indents.last().expect("base indentation exists");
            if visual != target.visual {
                self.error_at(
                    "unindent does not match any outer indentation level",
                    start,
                    self.offset,
                    line,
                    column,
                );
            } else if alternate != target.alternate {
                self.error_at(
                    "inconsistent use of tabs and spaces in indentation",
                    start,
                    self.offset,
                    line,
                    column,
                );
            }
        } else if alternate != current.alternate {
            self.error_at(
                "inconsistent use of tabs and spaces in indentation",
                start,
                self.offset,
                line,
                column,
            );
        }
    }

    fn scan_comment(&mut self) {
        let start = self.offset;
        let line = self.line;
        let column = self.column;
        while self.peek_char().is_some_and(|ch| ch != '\n' && ch != '\r') {
            self.advance_char();
        }
        self.push(TokenKind::Comment, start, line, column);
    }

    fn scan_line_continuation(&mut self) {
        let start = self.offset;
        let line = self.line;
        let column = self.column;
        self.advance_char();
        match self.peek_char() {
            Some('\n') => {
                self.advance_char();
                self.at_line_start = false;
            }
            Some('\r') => {
                self.advance_char();
                if self.peek_char() == Some('\n') {
                    self.advance_char();
                }
                self.at_line_start = false;
            }
            _ => self.error_at(
                "unexpected character after line-continuation character",
                start,
                self.offset,
                line,
                column,
            ),
        }
    }

    fn scan_name_or_prefixed_string(&mut self) {
        let start = self.offset;
        let line = self.line;
        let column = self.column;
        while self.peek_char().is_some_and(is_identifier_continue) {
            self.advance_char();
        }
        let word = &self.source[start..self.offset];
        let prefix = word.to_ascii_lowercase();
        if matches!(
            prefix.as_str(),
            "r" | "u" | "b" | "f" | "t" | "br" | "rb" | "fr" | "rf" | "tr" | "rt"
        ) && matches!(self.peek_char(), Some('\'' | '"'))
        {
            self.scan_string(Some((start, line, column)));
        } else {
            self.push(TokenKind::Name, start, line, column);
        }
    }

    fn scan_string(&mut self, prefix: Option<(usize, usize, usize)>) {
        let (start, line, column) = prefix.unwrap_or((self.offset, self.line, self.column));
        let prefix_text = &self.source[start..self.offset];
        let prefix = prefix_text.to_ascii_lowercase();
        let token_kind = if prefix.contains('b') {
            TokenKind::Bytes
        } else if prefix.contains('f') {
            TokenKind::FString
        } else if prefix.contains('t') {
            TokenKind::TemplateString
        } else {
            TokenKind::String
        };
        let quote = self.peek_char().expect("string quote exists");
        self.advance_char();
        let triple = self.peek_char() == Some(quote) && self.peek_second_char() == Some(quote);
        if triple {
            self.advance_char();
            self.advance_char();
        }
        let mut terminated = false;
        while let Some(ch) = self.peek_char() {
            if ch == '\\' {
                self.advance_char();
                if self.peek_char().is_some() {
                    self.advance_char();
                }
                continue;
            }
            if ch == quote {
                self.advance_char();
                if !triple
                    || (self.peek_char() == Some(quote) && self.peek_next_char() == Some(quote))
                {
                    if triple {
                        self.advance_char();
                        self.advance_char();
                    }
                    terminated = true;
                    break;
                }
                continue;
            }
            if !triple && (ch == '\n' || ch == '\r') {
                break;
            }
            self.advance_char();
        }
        if !terminated {
            self.error_at(
                "unterminated string literal",
                start,
                self.offset,
                line,
                column,
            );
        }
        self.push(token_kind, start, line, column);
    }

    fn scan_number(&mut self) {
        let start = self.offset;
        let line = self.line;
        let column = self.column;
        let mut previous_underscore = false;
        while let Some(ch) = self.peek_char() {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' {
                previous_underscore = ch == '_';
                self.advance_char();
            } else if (ch == '+' || ch == '-')
                && matches!(self.previous_char(), Some('e' | 'E' | 'j' | 'J'))
            {
                previous_underscore = false;
                self.advance_char();
            } else {
                break;
            }
        }
        if previous_underscore {
            self.error_at(
                "numeric literal cannot end with an underscore",
                start,
                self.offset,
                line,
                column,
            );
        }
        self.push(TokenKind::Number, start, line, column);
    }

    fn scan_operator(&mut self) {
        let start = self.offset;
        let line = self.line;
        let column = self.column;
        let remaining = &self.source[self.offset..];
        if let Some(operator) = OPERATORS
            .iter()
            .find(|operator| remaining.starts_with(**operator))
        {
            for _ in operator.chars() {
                self.advance_char();
            }
            match *operator {
                "(" => self.delimiters.push(Delimiter {
                    value: '(',
                    offset: start,
                    line,
                    column,
                }),
                "[" => self.delimiters.push(Delimiter {
                    value: '[',
                    offset: start,
                    line,
                    column,
                }),
                "{" => self.delimiters.push(Delimiter {
                    value: '{',
                    offset: start,
                    line,
                    column,
                }),
                ")" | "]" | "}" => {
                    let expected = match *operator {
                        ")" => '(',
                        "]" => '[',
                        "}" => '{',
                        _ => unreachable!("closing delimiter is exhaustive"),
                    };
                    if self
                        .delimiters
                        .last()
                        .is_some_and(|opening| opening.value == expected)
                    {
                        self.delimiters.pop();
                    } else {
                        self.error_at(
                            "unmatched or mismatched closing delimiter",
                            start,
                            self.offset,
                            line,
                            column,
                        );
                    }
                }
                _ => {}
            }
            self.push(TokenKind::Operator, start, line, column);
        } else {
            self.advance_char();
            self.error_at(
                "invalid character in source",
                start,
                self.offset,
                line,
                column,
            );
        }
    }

    fn push(&mut self, kind: TokenKind, start: usize, line: usize, column: usize) {
        self.tokens.push(Token {
            kind,
            text: self.source[start..self.offset].to_owned(),
            span: TextSpan::new(byte_offset(start), byte_offset(self.offset)),
            line,
            column,
        });
    }

    fn error_at(&mut self, message: &str, start: usize, end: usize, line: usize, column: usize) {
        self.errors.push(LexError {
            message: message.to_owned(),
            span: TextSpan::new(byte_offset(start), byte_offset(end)),
            line,
            column,
        });
    }

    fn peek_char(&self) -> Option<char> {
        self.source.get(self.offset..)?.chars().next()
    }

    fn peek_next_char(&self) -> Option<char> {
        let mut chars = self.source.get(self.offset..)?.chars();
        chars.next()?;
        chars.next()
    }

    fn peek_second_char(&self) -> Option<char> {
        let mut chars = self.source.get(self.offset..)?.chars();
        chars.next()?;
        chars.next()
    }

    fn previous_char(&self) -> Option<char> {
        self.source.get(..self.offset)?.chars().next_back()
    }

    fn advance_char(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.offset += ch.len_utf8();
        if ch == '\n' || (ch == '\r' && self.peek_char() != Some('\n')) {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(ch)
    }
}

fn byte_offset(offset: usize) -> u32 {
    u32::try_from(offset).expect("Hertz source files cannot exceed 4 GiB")
}

fn is_identifier_start(ch: char) -> bool {
    ch == '_' || unicode_ident::is_xid_start(ch)
}

fn is_identifier_continue(ch: char) -> bool {
    ch == '_' || unicode_ident::is_xid_continue(ch)
}

#[cfg(test)]
mod tests {
    use super::{TokenKind, lex};

    #[test]
    fn emits_python_indentation_tokens_and_utf8_spans() {
        let tokens = lex("def café():\n    return 1\n").expect("valid source");
        assert!(tokens.iter().any(|token| token.kind == TokenKind::Indent));
        assert!(tokens.iter().any(|token| token.kind == TokenKind::Dedent));
        let name = tokens
            .iter()
            .find(|token| token.text == "café")
            .expect("unicode identifier");
        assert_eq!(
            &"def café():\n    return 1\n"[name.span.start as usize..name.span.end as usize],
            "café"
        );
    }

    #[test]
    fn preserves_comments_and_multiline_string_tokens() {
        let tokens = lex("value = '''first\nsecond''' # note\n").expect("valid source");
        assert!(
            tokens
                .iter()
                .any(|token| token.kind == TokenKind::String && token.text.contains("second"))
        );
        assert!(tokens.iter().any(|token| token.kind == TokenKind::Comment));
    }

    #[test]
    fn ignores_newlines_inside_parentheses() {
        let tokens = lex("value = (1 +\n         2)\n").expect("valid source");
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind == TokenKind::Newline)
                .count(),
            1
        );
    }

    #[test]
    fn rejects_unterminated_strings_bad_dedents_and_mismatched_delimiters() {
        assert!(lex("value = 'unfinished\n").is_err());
        assert!(lex("if True:\n    pass\n  pass\n").is_err());
        assert!(lex("value = ([1, 2})\n").is_err());
        assert!(lex("value = (1 + 2\n").is_err());
    }

    #[test]
    fn recognizes_compound_operators_and_string_prefixes() {
        let tokens = lex("value: str = rf\"{name!r}\"; count **= 2\n").expect("valid source");
        assert!(
            tokens
                .iter()
                .any(|token| token.kind == TokenKind::FString && token.text.starts_with("rf"))
        );
        assert!(tokens.iter().any(|token| token.text == "**="));
        let typed_strings = lex("raw = b'bytes'\nformatted = f'{raw}'\ntemplate = t'{raw}'\n")
            .expect("typed string literals");
        assert!(
            typed_strings
                .iter()
                .any(|token| token.kind == TokenKind::Bytes)
        );
        assert!(
            typed_strings
                .iter()
                .any(|token| token.kind == TokenKind::FString)
        );
        assert!(
            typed_strings
                .iter()
                .any(|token| token.kind == TokenKind::TemplateString)
        );
    }
}

#[cfg(test)]
mod hertz_profile_fixture_tests {
    use super::{TokenKind, lex};

    #[test]
    fn lexes_the_hertz_profile_fixture_without_losing_layout() {
        let source = include_str!("../tests/fixtures/hertz_profile_syntax.py");
        let tokens = lex(source).expect("the Python 3.14 syntax fixture should tokenize");
        assert!(tokens.iter().any(|token| token.kind == TokenKind::Indent));
        assert!(tokens.iter().any(|token| token.kind == TokenKind::Dedent));
        assert_eq!(
            tokens.last().map(|token| token.kind),
            Some(TokenKind::EndOfFile)
        );
    }
}
