//! Hertz-owned recursive-descent / Pratt parser for the supported Python grammar subset.
//! The parser consumes the Rust lexer directly; it never delegates parsing to an external crate.

use crate::ast::{
    self, ClassDef, Constant, Expr, FunctionDef, Keyword, Module, Parameter, ParameterKind, Stmt,
};
use crate::lexer::{self, TextSpan, Token, TokenKind};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParserError {
    pub message: String,
    pub span: TextSpan,
    pub line: usize,
    pub column: usize,
}

///
/// # Errors
/// Returns lexical or syntactic diagnostics when the source is malformed.
pub fn parse_module(source: &str) -> Result<Module, Vec<ParserError>> {
    let tokens = lexer::lex(source).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| ParserError {
                message: error.message,
                span: error.span,
                line: error.line,
                column: error.column,
            })
            .collect::<Vec<_>>()
    })?;
    Parser {
        tokens,
        index: 0,
        errors: Vec::new(),
    }
    .module()
}

struct Parser {
    tokens: Vec<Token>,
    index: usize,
    errors: Vec<ParserError>,
}
impl Parser {
    fn module(mut self) -> Result<Module, Vec<ParserError>> {
        let start = self.current().span.start;
        let mut body = Vec::new();
        while !self.at(TokenKind::EndOfFile) {
            if self.consume(TokenKind::Newline) || self.consume_text(";") {
                continue;
            }
            let before = self.index;
            if let Some(statement) = self.statement() {
                body.push(statement);
            } else {
                self.recover_line();
                if !self.errors.is_empty() {
                    break;
                }
            }
            if before == self.index {
                self.bump();
            }
        }
        if self.errors.is_empty() {
            Ok(Module {
                body,
                span: TextSpan::new(start, self.current().span.end),
            })
        } else {
            Err(self.errors)
        }
    }
    #[allow(clippy::too_many_lines)]
    fn statement(&mut self) -> Option<Stmt> {
        if self.consume_text("@") {
            let mut decorators = Vec::new();
            loop {
                decorators.push(self.expression(0)?);
                self.expect_kind(TokenKind::Newline)?;
                if !self.consume_text("@") {
                    break;
                }
            }
            if self.consume_text("async") {
                self.expect_text("def")?;
                return self.function_with_decorators(true, decorators);
            }
            if self.consume_text("def") {
                return self.function_with_decorators(false, decorators);
            }
            if self.consume_text("class") {
                return self.class_definition(decorators);
            }
            self.error("decorators must precede a function or class definition");
            return None;
        }
        if self.consume_text("async") {
            if self.consume_text("def") {
                return self.function(true);
            }
            self.error("expected 'def' after 'async'");
            return None;
        }
        if self.consume_text("def") {
            return self.function(false);
        }
        if self.consume_text("class") {
            return self.class_definition(Vec::new());
        }
        if self.consume_text("import") {
            let mut aliases = Vec::new();
            loop {
                let name = self.dotted_name()?;
                let as_name = if self.consume_text("as") {
                    Some(self.expect_kind(TokenKind::Name)?.text.clone())
                } else {
                    None
                };
                aliases.push(ast::Alias { name, as_name });
                if !self.consume_text(",") {
                    break;
                }
            }
            self.end_line();
            return Some(Stmt::Import(aliases));
        }
        if self.consume_text("from") {
            let mut level = 0_u32;
            while self.consume_text(".") {
                level = level.saturating_add(1);
            }
            let module = if self.at(TokenKind::Name) {
                Some(self.dotted_name()?)
            } else {
                None
            };
            self.expect_text("import")?;
            let parenthesized = self.consume_text("(");
            let mut names = Vec::new();
            loop {
                let name = if self.consume_text("*") {
                    "*".to_owned()
                } else {
                    self.expect_kind(TokenKind::Name)?.text.clone()
                };
                let as_name = if self.consume_text("as") {
                    Some(self.expect_kind(TokenKind::Name)?.text.clone())
                } else {
                    None
                };
                names.push(ast::Alias { name, as_name });
                if !self.consume_text(",") {
                    break;
                }
                if parenthesized && self.at_text(")") {
                    break;
                }
            }
            if parenthesized {
                self.expect_text(")")?;
            }
            self.end_line();
            return Some(Stmt::ImportFrom {
                module,
                names,
                level,
            });
        }
        if self.consume_text("return") {
            let value = if self.at(TokenKind::Newline) || self.at(TokenKind::EndOfFile) {
                None
            } else {
                self.expression(0)
            };
            self.end_line();
            return Some(Stmt::Return(value));
        }
        if self.consume_text("pass") {
            self.end_line();
            return Some(Stmt::Pass);
        }
        if self.consume_text("break") {
            self.end_line();
            return Some(Stmt::Break);
        }
        if self.consume_text("continue") {
            self.end_line();
            return Some(Stmt::Continue);
        }
        if self.consume_text("if") {
            return self.if_statement();
        }
        if self.consume_text("while") {
            let test = self.expression(0)?;
            self.expect_text(":")?;
            let body = self.suite()?;
            return Some(Stmt::While {
                test,
                body,
                else_body: Vec::new(),
            });
        }
        if self.consume_text("for") {
            let target = self.expression(0)?;
            self.expect_text("in")?;
            let iterator = self.expression(0)?;
            self.expect_text(":")?;
            let body = self.suite()?;
            return Some(Stmt::For {
                target,
                iterator,
                body,
                else_body: Vec::new(),
                is_async: false,
            });
        }
        let first = self.expression(0)?;
        if self.consume_text(":") {
            let annotation = self.expression(0)?;
            let value = if self.consume_text("=") {
                self.expression(0)
            } else {
                None
            };
            self.end_line();
            return Some(Stmt::AnnAssign {
                target: first,
                annotation,
                value,
                simple: true,
            });
        }
        if self.consume_text("=") {
            let value = self.expression(0)?;
            self.end_line();
            return Some(Stmt::Assign {
                targets: vec![first],
                value,
                type_comment: None,
            });
        }
        self.end_line();
        Some(Stmt::Expr(first))
    }
    fn dotted_name(&mut self) -> Option<String> {
        let mut name = self.expect_kind(TokenKind::Name)?.text.clone();
        while self.consume_text(".") {
            let segment = self.expect_kind(TokenKind::Name)?.text.clone();
            name.push('.');
            name.push_str(&segment);
        }
        Some(name)
    }

    fn function(&mut self, is_async: bool) -> Option<Stmt> {
        self.function_with_decorators(is_async, Vec::new())
    }
    fn function_with_decorators(&mut self, is_async: bool, decorators: Vec<Expr>) -> Option<Stmt> {
        let start = self.previous().span.start;
        let name = self.expect_kind(TokenKind::Name)?.text.clone();
        self.expect_text("(")?;
        let mut parameters: Vec<Parameter> = Vec::new();
        let mut kind = ParameterKind::PositionalOrKeyword;
        while !self.at_text(")") && !self.at(TokenKind::EndOfFile) {
            if self.consume_text("/") {
                for p in &mut parameters {
                    if matches!(p.kind, ParameterKind::PositionalOrKeyword) {
                        p.kind = ParameterKind::PositionalOnly;
                    }
                }
            } else if self.consume_text("*") {
                kind = ParameterKind::KeywordOnly;
            } else {
                let vararg = self.consume_text("**") || self.consume_text("*");
                let pname = self.expect_kind(TokenKind::Name)?.text.clone();
                let annotation = if self.consume_text(":") {
                    Some(self.expression(0)?)
                } else {
                    None
                };
                let default = if self.consume_text("=") {
                    Some(self.expression(0)?)
                } else {
                    None
                };
                parameters.push(Parameter {
                    name: pname,
                    kind: if vararg {
                        if self.previous_text("**") {
                            ParameterKind::VarKeyword
                        } else {
                            ParameterKind::VarArgs
                        }
                    } else {
                        kind
                    },
                    annotation,
                    default,
                });
            }
            if !self.consume_text(",") {
                break;
            }
        }
        self.expect_text(")")?;
        let returns = if self.consume_text("->") {
            Some(self.expression(0)?)
        } else {
            None
        };
        self.expect_text(":")?;
        let body = self.suite()?;
        let end = self.previous().span.end;
        Some(Stmt::FunctionDef(FunctionDef {
            span: TextSpan::new(start, end),
            name,
            parameters,
            body,
            decorators,
            returns,
            type_parameters: Vec::new(),
            is_async,
        }))
    }
    fn class_definition(&mut self, decorators: Vec<Expr>) -> Option<Stmt> {
        let name = self.expect_kind(TokenKind::Name)?.text.clone();
        let mut bases = Vec::new();
        let mut keywords = Vec::new();
        if self.consume_text("(") {
            while !self.at_text(")") && !self.at(TokenKind::EndOfFile) {
                let value = self.expression(0)?;
                if self.consume_text("=") {
                    let Expr::Name(keyword) = value else {
                        self.error("class keyword must be a name");
                        return None;
                    };
                    keywords.push(Keyword {
                        name: Some(keyword),
                        value: self.expression(0)?,
                    });
                } else {
                    bases.push(value);
                }
                if !self.consume_text(",") {
                    break;
                }
            }
            self.expect_text(")")?;
        }
        self.expect_text(":")?;
        let body = self.suite()?;
        Some(Stmt::ClassDef(ClassDef {
            name,
            bases,
            keywords,
            body,
            decorators,
            type_parameters: Vec::new(),
        }))
    }
    fn if_statement(&mut self) -> Option<Stmt> {
        let test = self.expression(0)?;
        self.expect_text(":")?;
        let body = self.suite()?;
        let mut else_body = Vec::new();
        if self.consume_text("else") {
            self.expect_text(":")?;
            else_body = self.suite()?;
        }
        Some(Stmt::If {
            test,
            body,
            else_body,
        })
    }
    fn suite(&mut self) -> Option<Vec<Stmt>> {
        if self.consume(TokenKind::Newline) {
            self.expect_kind(TokenKind::Indent)?;
            let mut body = Vec::new();
            while !self.at(TokenKind::Dedent) && !self.at(TokenKind::EndOfFile) {
                if self.consume(TokenKind::Newline) {
                    continue;
                }
                let before = self.index;
                if let Some(stmt) = self.statement() {
                    body.push(stmt);
                } else {
                    self.recover_line();
                    if !self.errors.is_empty() {
                        break;
                    }
                }
                if before == self.index {
                    self.bump();
                }
            }
            self.consume(TokenKind::Dedent);
            Some(body)
        } else {
            let stmt = self.statement()?;
            Some(vec![stmt])
        }
    }
    fn expression(&mut self, min_bp: u8) -> Option<Expr> {
        let mut lhs = self.prefix()?;
        loop {
            if self.at_text("(") {
                if 90 < min_bp {
                    break;
                }
                self.bump();
                let mut args = Vec::new();
                while !self.at_text(")") && !self.at(TokenKind::EndOfFile) {
                    let value = self.expression(0)?;
                    args.push(ast::CallArgument::Positional(value));
                    if !self.consume_text(",") {
                        break;
                    }
                }
                self.expect_text(")")?;
                lhs = Expr::Call {
                    function: Box::new(lhs),
                    arguments: args,
                };
                continue;
            }
            if self.consume_text("[") {
                let first = self.expression(0)?;
                let slice = if self.consume_text(",") {
                    let mut elements = vec![first];
                    while !self.at_text("]") && !self.at(TokenKind::EndOfFile) {
                        elements.push(self.expression(0)?);
                        if !self.consume_text(",") {
                            break;
                        }
                    }
                    Expr::Tuple(elements)
                } else {
                    first
                };
                self.expect_text("]")?;
                lhs = Expr::Subscript {
                    value: Box::new(lhs),
                    slice: Box::new(slice),
                };
                continue;
            }
            if self.consume_text(".") {
                let name = self.expect_kind(TokenKind::Name)?.text.clone();
                lhs = Expr::Attribute {
                    value: Box::new(lhs),
                    name,
                };
                continue;
            }
            let Some((left_bp, right_bp, op)) = self.infix() else {
                break;
            };
            if left_bp < min_bp {
                break;
            }
            self.bump();
            if op == "and" || op == "or" {
                let rhs = self.expression(right_bp)?;
                let mut values = match lhs {
                    Expr::Boolean { operator, values } if operator == op => values,
                    other => vec![other],
                };
                values.push(rhs);
                lhs = Expr::Boolean {
                    operator: op,
                    values,
                };
            } else if matches!(op.as_str(), "==" | "!=" | "<" | "<=" | ">" | ">=") {
                let rhs = self.expression(right_bp)?;
                lhs = Expr::Compare {
                    left: Box::new(lhs),
                    operators: vec![op],
                    comparators: vec![rhs],
                };
            } else {
                let rhs = self.expression(right_bp)?;
                lhs = Expr::Binary {
                    left: Box::new(lhs),
                    operator: op,
                    right: Box::new(rhs),
                };
            }
        }
        Some(lhs)
    }
    fn prefix(&mut self) -> Option<Expr> {
        if self.consume_text("not")
            || self.consume_text("+")
            || self.consume_text("-")
            || self.consume_text("~")
        {
            let op = self.previous().text.clone();
            return Some(Expr::Unary {
                operator: op,
                operand: Box::new(self.expression(70)?),
            });
        }
        if self.consume_text("await") {
            return Some(Expr::Await(Box::new(self.expression(70)?)));
        }
        if self.consume_text("(") {
            let first = self.expression(0)?;
            if self.consume_text(",") {
                let mut values = vec![first];
                while !self.at_text(")") {
                    values.push(self.expression(0)?);
                    if !self.consume_text(",") {
                        break;
                    }
                }
                self.expect_text(")")?;
                return Some(Expr::Tuple(values));
            }
            self.expect_text(")")?;
            return Some(first);
        }
        if self.consume_text("[") {
            let mut values = Vec::new();
            while !self.at_text("]") && !self.at(TokenKind::EndOfFile) {
                values.push(self.expression(0)?);
                if !self.consume_text(",") {
                    break;
                }
            }
            self.expect_text("]")?;
            return Some(Expr::List(values));
        }
        let token = self.current().clone();
        self.bump();
        match token.kind {
            TokenKind::Name => Some(match token.text.as_str() {
                "None" => Expr::Constant(Constant::None),
                "True" => Expr::Constant(Constant::Bool(true)),
                "False" => Expr::Constant(Constant::Bool(false)),
                _ => Expr::Name(token.text),
            }),
            TokenKind::Number => Some(if token.text.contains(['.', 'e', 'E']) {
                Expr::Constant(Constant::Float(token.text))
            } else {
                Expr::Constant(Constant::Integer(token.text))
            }),
            TokenKind::String => Some(Expr::Constant(Constant::String(
                token.text.trim_matches(['\'', '"']).to_owned(),
            ))),
            _ => {
                self.errors.push(ParserError {
                    message: format!("expected expression, found '{}'", token.text),
                    span: token.span,
                    line: token.line,
                    column: token.column,
                });
                None
            }
        }
    }
    fn infix(&self) -> Option<(u8, u8, String)> {
        let text = self.current().text.as_str();
        let (l, r) = match text {
            "or" => (10, 11),
            "and" => (20, 21),
            "==" | "!=" | "<" | "<=" | ">" | ">=" => (30, 31),
            "+" | "-" => (40, 41),
            "*" | "/" | "//" | "%" | "@" => (50, 51),
            "**" => (60, 60),
            _ => return None,
        };
        Some((l, r, text.to_owned()))
    }
    fn end_line(&mut self) {
        while self.consume_text(";") {}
        self.consume(TokenKind::Newline);
    }
    fn recover_line(&mut self) {
        while !self.at(TokenKind::Newline)
            && !self.at(TokenKind::Dedent)
            && !self.at(TokenKind::EndOfFile)
        {
            self.bump();
        }
        self.consume(TokenKind::Newline);
    }
    fn error(&mut self, message: &str) {
        let t = self.current();
        self.errors.push(ParserError {
            message: message.into(),
            span: t.span,
            line: t.line,
            column: t.column,
        });
    }
    fn expect_text(&mut self, text: &str) -> Option<()> {
        if self.consume_text(text) {
            Some(())
        } else {
            self.error(&format!("expected '{text}'"));
            None
        }
    }
    fn expect_kind(&mut self, kind: TokenKind) -> Option<Token> {
        if self.at(kind) {
            Some(self.bump().clone())
        } else {
            self.error(&format!("expected {kind:?}"));
            None
        }
    }
    fn at(&self, kind: TokenKind) -> bool {
        self.current().kind == kind
    }
    fn at_text(&self, text: &str) -> bool {
        self.current().text == text
    }
    fn consume(&mut self, kind: TokenKind) -> bool {
        if self.at(kind) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn consume_text(&mut self, text: &str) -> bool {
        if self.at_text(text) {
            self.bump();
            true
        } else {
            false
        }
    }
    fn previous_text(&self, text: &str) -> bool {
        self.index > 0 && self.tokens[self.index - 1].text == text
    }
    fn current(&self) -> &Token {
        &self.tokens[self.index.min(self.tokens.len() - 1)]
    }
    fn previous(&self) -> &Token {
        &self.tokens[self.index.saturating_sub(1)]
    }
    fn bump(&mut self) -> &Token {
        let i = self.index;
        if self.index + 1 < self.tokens.len() {
            self.index += 1;
        }
        &self.tokens[i]
    }
}

#[cfg(test)]
mod tests {
    use super::parse_module;
    use crate::ast::Stmt;
    #[test]
    fn parses_classes_and_decorated_functions() {
        let module = parse_module("@trace\ndef build(value: int) -> int:\n    return value\n\nclass Box(Base):\n    pass\n").expect("valid definitions");
        assert_eq!(module.body.len(), 2);
        let Stmt::FunctionDef(function) = &module.body[0] else {
            panic!("function expected")
        };
        assert_eq!(function.decorators.len(), 1);
        let Stmt::ClassDef(class) = &module.body[1] else {
            panic!("class expected")
        };
        assert_eq!(class.name, "Box");
        assert_eq!(class.bases.len(), 1);
    }
    #[test]
    fn parses_functions_assignments_and_control_flow_without_external_parser() {
        let module = parse_module("def add(a: int, b: int) -> int:\n    result: int = a + b\n    if result > 0:\n        return result\n    else:\n        return 0\n").expect("valid module");
        assert_eq!(module.body.len(), 1);
        let Stmt::FunctionDef(function) = &module.body[0] else {
            panic!("function expected")
        };
        assert_eq!(function.name, "add");
        assert_eq!(function.body.len(), 2);
    }
}
