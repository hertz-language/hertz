#![allow(clippy::many_single_char_names, clippy::too_many_lines)]

use std::env;
use std::fs;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq)]
enum TokenKind {
    Ident(String),
    Number(i64),
    String(String),
    Newline,
    Indent,
    Dedent,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Equal,
    EqualEqual,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Colon,
    Comma,
    LParen,
    RParen,
    Arrow,
    Eof,
}
#[derive(Debug, Clone)]
struct Token {
    kind: TokenKind,
    line: usize,
    col: usize,
}
#[derive(Debug)]
struct HertzError {
    line: usize,
    col: usize,
    message: String,
}
impl HertzError {
    fn new(line: usize, col: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            col,
            message: message.into(),
        }
    }
}
struct Lexer<'a> {
    source: &'a str,
    line: usize,
    indent: Vec<usize>,
    tokens: Vec<Token>,
}
impl<'a> Lexer<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            line: 1,
            indent: vec![0],
            tokens: vec![],
        }
    }
    fn push(&mut self, kind: TokenKind, col: usize) {
        self.tokens.push(Token {
            kind,
            line: self.line,
            col,
        });
    }
    fn scan(mut self) -> Result<Vec<Token>, HertzError> {
        for (line_index, raw) in self.source.lines().enumerate() {
            self.line = line_index + 1;
            let line = raw.trim_end_matches('\r');
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            let prefix = line.len() - line.trim_start_matches([' ', '\t']).len();
            if line[..prefix].contains('\t') {
                return Err(HertzError::new(
                    self.line,
                    1,
                    "tabs are not allowed for indentation; use spaces",
                ));
            }
            if prefix > *self.indent.last().unwrap() {
                self.indent.push(prefix);
                self.push(TokenKind::Indent, 1);
            } else if prefix < *self.indent.last().unwrap() {
                while prefix < *self.indent.last().unwrap() {
                    self.indent.pop();
                    self.push(TokenKind::Dedent, 1);
                }
                if prefix != *self.indent.last().unwrap() {
                    return Err(HertzError::new(self.line, 1, "inconsistent indentation"));
                }
            }
            let chars: Vec<char> = line[prefix..].chars().collect();
            let mut i = 0;
            while i < chars.len() {
                let ch = chars[i];
                let col = prefix + i + 1;
                if ch == ' ' {
                    i += 1;
                    continue;
                }
                if ch == '#' {
                    break;
                }
                if ch.is_ascii_alphabetic() || ch == '_' {
                    let start = i;
                    i += 1;
                    while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                        i += 1;
                    }
                    self.push(TokenKind::Ident(chars[start..i].iter().collect()), col);
                    continue;
                }
                if ch.is_ascii_digit() {
                    let start = i;
                    i += 1;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                    let value =
                        chars[start..i]
                            .iter()
                            .collect::<String>()
                            .parse()
                            .map_err(|_| {
                                HertzError::new(self.line, col, "integer literal out of range")
                            })?;
                    self.push(TokenKind::Number(value), col);
                    continue;
                }
                if ch == '"' || ch == '\'' {
                    let quote = ch;
                    let start = i;
                    i += 1;
                    let mut value = String::new();
                    while i < chars.len() && chars[i] != quote {
                        if chars[i] == '\\' {
                            i += 1;
                            if i >= chars.len() {
                                break;
                            }
                            value.push(match chars[i] {
                                'n' => '\n',
                                't' => '\t',
                                '\\' => '\\',
                                '"' => '"',
                                '\'' => '\'',
                                c => c,
                            });
                        } else {
                            value.push(chars[i]);
                        }
                        i += 1;
                    }
                    if i >= chars.len() {
                        return Err(HertzError::new(
                            self.line,
                            start + prefix + 1,
                            "unterminated string literal",
                        ));
                    }
                    i += 1;
                    self.push(TokenKind::String(value), start + prefix + 1);
                    continue;
                }
                let next = chars.get(i + 1).copied();
                let (kind, width) = match (ch, next) {
                    ('-', Some('>')) => (TokenKind::Arrow, 2),
                    ('=', Some('=')) => (TokenKind::EqualEqual, 2),
                    ('!', Some('=')) => (TokenKind::BangEqual, 2),
                    ('<', Some('=')) => (TokenKind::LessEqual, 2),
                    ('>', Some('=')) => (TokenKind::GreaterEqual, 2),
                    ('+', _) => (TokenKind::Plus, 1),
                    ('-', _) => (TokenKind::Minus, 1),
                    ('*', _) => (TokenKind::Star, 1),
                    ('/', _) => (TokenKind::Slash, 1),
                    ('%', _) => (TokenKind::Percent, 1),
                    ('=', _) => (TokenKind::Equal, 1),
                    ('<', _) => (TokenKind::Less, 1),
                    ('>', _) => (TokenKind::Greater, 1),
                    (':', _) => (TokenKind::Colon, 1),
                    (',', _) => (TokenKind::Comma, 1),
                    ('(', _) => (TokenKind::LParen, 1),
                    (')', _) => (TokenKind::RParen, 1),
                    _ => {
                        return Err(HertzError::new(
                            self.line,
                            col,
                            format!("unexpected character '{ch}'"),
                        ));
                    }
                };
                self.push(kind, col);
                i += width;
            }
            self.push(TokenKind::Newline, line.len() + 1);
        }
        while self.indent.len() > 1 {
            self.indent.pop();
            self.push(TokenKind::Dedent, 1);
        }
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            line: self.source.lines().count().max(1),
            col: 1,
        });
        Ok(self.tokens)
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Type {
    I32,
    I64,
    Bool,
    Str,
    Unit,
}
#[derive(Debug, Clone)]
enum Expr {
    Int(i64),
    Bool(bool),
    Str(String),
    Var(String),
    Unary(TokenKind, Box<Expr>),
    Binary(Box<Expr>, TokenKind, Box<Expr>),
    Call(String, Vec<Expr>),
}
#[derive(Debug, Clone)]
enum Stmt {
    Let(String, Type, Expr),
    Assign(String, Expr),
    Print(Expr),
    Expr(Expr),
    Return(Option<Expr>),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
}
#[derive(Debug, Clone)]
struct Function {
    name: String,
    params: Vec<(String, Type)>,
    result: Type,
    body: Vec<Stmt>,
    line: usize,
}
struct Program {
    functions: Vec<Function>,
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}
impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, at: 0 }
    }
    fn current(&self) -> &Token {
        &self.tokens[self.at.min(self.tokens.len() - 1)]
    }
    fn error(&self, message: impl Into<String>) -> HertzError {
        HertzError::new(self.current().line, self.current().col, message)
    }
    fn check(&self, kind: &TokenKind) -> bool {
        self.current().kind == *kind
    }
    fn advance(&mut self) -> Token {
        let t = self.current().clone();
        if !self.check(&TokenKind::Eof) {
            self.at += 1;
        }
        t
    }
    fn matches(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }
    fn expect(&mut self, kind: &TokenKind, message: &str) -> Result<(), HertzError> {
        if self.matches(kind) {
            Ok(())
        } else {
            Err(self.error(message))
        }
    }
    fn at_ident(&self, s: &str) -> bool {
        matches!(&self.current().kind,TokenKind::Ident(v) if v==s)
    }
    fn take_ident(&mut self) -> Result<String, HertzError> {
        if let TokenKind::Ident(s) = self.advance().kind {
            Ok(s)
        } else {
            Err(self.error("expected identifier"))
        }
    }
    fn skip_newlines(&mut self) {
        while self.matches(&TokenKind::Newline) {}
    }
    fn parse_type(&mut self) -> Result<Type, HertzError> {
        let t = self.current().clone();
        if let TokenKind::Ident(s) = self.advance().kind {
            match s.as_str() {
                "i32" => Ok(Type::I32),
                "i64" => Ok(Type::I64),
                "bool" => Ok(Type::Bool),
                "str" => Ok(Type::Str),
                "None" | "unit" => Ok(Type::Unit),
                _ => Err(HertzError::new(
                    t.line,
                    t.col,
                    format!("unknown type '{s}'"),
                )),
            }
        } else {
            Err(self.error("expected a type (i32, i64, bool, str, None)"))
        }
    }
    fn parse(mut self) -> Result<Program, HertzError> {
        let mut functions = vec![];
        self.skip_newlines();
        while !self.check(&TokenKind::Eof) {
            functions.push(self.function()?);
            self.skip_newlines();
        }
        if functions.is_empty() {
            return Err(self.error("program must define at least one function"));
        }
        let mut names = std::collections::HashSet::new();
        for f in &functions {
            if !names.insert(f.name.clone()) {
                return Err(HertzError::new(
                    f.line,
                    1,
                    format!("duplicate function '{}'", f.name),
                ));
            }
        }
        if !names.contains("main") {
            return Err(HertzError::new(1, 1, "program must define fn main()"));
        }
        Ok(Program { functions })
    }
    fn function(&mut self) -> Result<Function, HertzError> {
        let line = self.current().line;
        if !self.at_ident("fn") {
            return Err(self.error("expected 'fn'"));
        }
        self.advance();
        let name = self.take_ident()?;
        self.expect(&TokenKind::LParen, "expected '(' after function name")?;
        let mut params = vec![];
        if !self.check(&TokenKind::RParen) {
            loop {
                let p = self.take_ident()?;
                self.expect(&TokenKind::Colon, "expected ':' after parameter name")?;
                params.push((p, self.parse_type()?));
                if !self.matches(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen, "expected ')' after parameters")?;
        let result = if self.matches(&TokenKind::Arrow) {
            self.parse_type()?
        } else {
            Type::Unit
        };
        self.expect(&TokenKind::Colon, "expected ':' before function body")?;
        self.expect(
            &TokenKind::Newline,
            "expected newline after function declaration",
        )?;
        self.expect(&TokenKind::Indent, "expected an indented function body")?;
        let body = self.block()?;
        Ok(Function {
            name,
            params,
            result,
            body,
            line,
        })
    }
    fn block(&mut self) -> Result<Vec<Stmt>, HertzError> {
        let mut body = vec![];
        self.skip_newlines();
        while !self.check(&TokenKind::Dedent) && !self.check(&TokenKind::Eof) {
            body.push(self.statement()?);
            self.skip_newlines();
        }
        self.expect(&TokenKind::Dedent, "expected end of block")?;
        Ok(body)
    }
    fn statement(&mut self) -> Result<Stmt, HertzError> {
        if self.at_ident("let") {
            self.advance();
            let n = self.take_ident()?;
            self.expect(&TokenKind::Colon, "expected ':' after variable name")?;
            let t = self.parse_type()?;
            self.expect(&TokenKind::Equal, "expected '=' in declaration")?;
            let e = self.expression(0)?;
            self.expect(&TokenKind::Newline, "expected end of line")?;
            return Ok(Stmt::Let(n, t, e));
        }
        if self.at_ident("print") {
            self.advance();
            self.expect(&TokenKind::LParen, "expected '(' after print")?;
            let e = self.expression(0)?;
            self.expect(&TokenKind::RParen, "expected ')' after print value")?;
            self.expect(&TokenKind::Newline, "expected end of line")?;
            return Ok(Stmt::Print(e));
        }
        if self.at_ident("return") {
            self.advance();
            let e = if self.check(&TokenKind::Newline) {
                None
            } else {
                Some(self.expression(0)?)
            };
            self.expect(&TokenKind::Newline, "expected end of line")?;
            return Ok(Stmt::Return(e));
        }
        if self.at_ident("if") || self.at_ident("while") {
            let is_if = self.at_ident("if");
            self.advance();
            let c = self.expression(0)?;
            self.expect(&TokenKind::Colon, "expected ':' after condition")?;
            self.expect(&TokenKind::Newline, "expected newline after ':'")?;
            self.expect(&TokenKind::Indent, "expected indented block")?;
            let yes = self.block()?;
            if is_if {
                self.skip_newlines();
                let no = if self.at_ident("else") {
                    self.advance();
                    self.expect(&TokenKind::Colon, "expected ':' after else")?;
                    self.expect(&TokenKind::Newline, "expected newline after else")?;
                    self.expect(&TokenKind::Indent, "expected indented else block")?;
                    self.block()?
                } else {
                    vec![]
                };
                return Ok(Stmt::If(c, yes, no));
            }
            return Ok(Stmt::While(c, yes));
        }
        if let TokenKind::Ident(n) = self.current().kind.clone() {
            if self
                .tokens
                .get(self.at + 1)
                .is_some_and(|t| t.kind == TokenKind::Equal)
            {
                self.advance();
                self.advance();
                let e = self.expression(0)?;
                self.expect(&TokenKind::Newline, "expected end of line")?;
                return Ok(Stmt::Assign(n, e));
            }
        }
        let e = self.expression(0)?;
        self.expect(&TokenKind::Newline, "expected end of line")?;
        Ok(Stmt::Expr(e))
    }
    fn expression(&mut self, min: u8) -> Result<Expr, HertzError> {
        let mut left = self.prefix()?;
        loop {
            let (prec, op) = match self.current().kind {
                TokenKind::EqualEqual => (1, TokenKind::EqualEqual),
                TokenKind::BangEqual => (1, TokenKind::BangEqual),
                TokenKind::Less => (1, TokenKind::Less),
                TokenKind::LessEqual => (1, TokenKind::LessEqual),
                TokenKind::Greater => (1, TokenKind::Greater),
                TokenKind::GreaterEqual => (1, TokenKind::GreaterEqual),
                TokenKind::Plus => (2, TokenKind::Plus),
                TokenKind::Minus => (2, TokenKind::Minus),
                TokenKind::Star => (3, TokenKind::Star),
                TokenKind::Slash => (3, TokenKind::Slash),
                TokenKind::Percent => (3, TokenKind::Percent),
                _ => break,
            };
            if prec < min {
                break;
            }
            self.advance();
            let right = self.expression(prec + 1)?;
            left = Expr::Binary(Box::new(left), op, Box::new(right));
        }
        Ok(left)
    }
    fn prefix(&mut self) -> Result<Expr, HertzError> {
        let t = self.advance();
        match t.kind {
            TokenKind::Number(n) => Ok(Expr::Int(n)),
            TokenKind::String(s) => Ok(Expr::Str(s)),
            TokenKind::Minus => Ok(Expr::Unary(TokenKind::Minus, Box::new(self.expression(4)?))),
            TokenKind::Ident(ref n) if n == "true" => Ok(Expr::Bool(true)),
            TokenKind::Ident(ref n) if n == "false" => Ok(Expr::Bool(false)),
            TokenKind::Ident(n) => {
                if self.matches(&TokenKind::LParen) {
                    let mut args = vec![];
                    if !self.check(&TokenKind::RParen) {
                        loop {
                            args.push(self.expression(0)?);
                            if !self.matches(&TokenKind::Comma) {
                                break;
                            }
                        }
                    }
                    self.expect(&TokenKind::RParen, "expected ')' after arguments")?;
                    Ok(Expr::Call(n, args))
                } else {
                    Ok(Expr::Var(n))
                }
            }
            TokenKind::LParen => {
                let e = self.expression(0)?;
                self.expect(&TokenKind::RParen, "expected ')'")?;
                Ok(e)
            }
            _ => Err(HertzError::new(t.line, t.col, "expected an expression")),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Int(i64),
    Bool(bool),
    Str(String),
    Unit,
}
impl Value {
    fn ty(&self) -> Type {
        match self {
            Self::Int(_) => Type::I64,
            Self::Bool(_) => Type::Bool,
            Self::Str(_) => Type::Str,
            Self::Unit => Type::Unit,
        }
    }
}
type Env = std::collections::HashMap<String, Value>;
enum Flow {
    Continue,
    Return(Value),
}
struct Runtime<'a> {
    functions: &'a std::collections::HashMap<String, Function>,
    output: Vec<String>,
    depth: usize,
}
impl Runtime<'_> {
    fn require_type(value: &Value, expected: &Type, line: usize) -> Result<(), HertzError> {
        let ok = matches!(
            (value, expected),
            (Value::Int(_), Type::I32 | Type::I64)
                | (Value::Bool(_), Type::Bool)
                | (Value::Str(_), Type::Str)
                | (Value::Unit, Type::Unit)
        );
        if ok {
            if let (Value::Int(n), Type::I32) = (value, expected) {
                if i32::try_from(*n).is_err() {
                    return Err(HertzError::new(line, 1, "integer does not fit in i32"));
                }
            }
            Ok(())
        } else {
            Err(HertzError::new(
                line,
                1,
                format!(
                    "type mismatch: expected {}, got {}",
                    type_name(expected),
                    type_name(&value.ty())
                ),
            ))
        }
    }
    fn call(&mut self, name: &str, args: Vec<Value>) -> Result<Value, HertzError> {
        let f = self
            .functions
            .get(name)
            .ok_or_else(|| HertzError::new(1, 1, format!("unknown function '{name}'")))?;
        if args.len() != f.params.len() {
            return Err(HertzError::new(
                f.line,
                1,
                format!(
                    "function '{name}' expects {} arguments, got {}",
                    f.params.len(),
                    args.len()
                ),
            ));
        }
        if self.depth >= 128 {
            return Err(HertzError::new(
                f.line,
                1,
                "maximum call depth (128) exceeded",
            ));
        }
        let mut env = Env::new();
        for ((p, t), v) in f.params.iter().zip(args) {
            Self::require_type(&v, t, f.line)?;
            env.insert(p.clone(), v);
        }
        self.depth += 1;
        let result = self.exec_block(&f.body, &mut env);
        self.depth -= 1;
        match result? {
            Flow::Return(v) => {
                Self::require_type(&v, &f.result, f.line)?;
                Ok(v)
            }
            Flow::Continue => {
                if f.result == Type::Unit {
                    Ok(Value::Unit)
                } else {
                    Err(HertzError::new(
                        f.line,
                        1,
                        format!("function '{}' must return {}", f.name, type_name(&f.result)),
                    ))
                }
            }
        }
    }
    fn exec_block(&mut self, body: &[Stmt], env: &mut Env) -> Result<Flow, HertzError> {
        for stmt in body {
            match stmt {
                Stmt::Let(n, t, e) => {
                    if env.contains_key(n) {
                        return Err(HertzError::new(1, 1, format!("'{n}' is already declared")));
                    }
                    let v = self.eval(e, env)?;
                    Self::require_type(&v, t, 1)?;
                    env.insert(n.clone(), v);
                }
                Stmt::Assign(n, e) => {
                    let ty = env
                        .get(n)
                        .ok_or_else(|| HertzError::new(1, 1, format!("unknown variable '{n}'")))?
                        .ty();
                    let v = self.eval(e, env)?;
                    Self::require_type(&v, &ty, 1)?;
                    env.insert(n.clone(), v);
                }
                Stmt::Print(e) => {
                    let v = self.eval(e, env)?;
                    self.output.push(display(&v));
                }
                Stmt::Expr(e) => {
                    self.eval(e, env)?;
                }
                Stmt::Return(e) => {
                    return Ok(Flow::Return(match e {
                        Some(x) => self.eval(x, env)?,
                        None => Value::Unit,
                    }));
                }
                Stmt::If(c, y, n) => {
                    let v = self.eval(c, env)?;
                    let Value::Bool(b) = v else {
                        return Err(HertzError::new(1, 1, "if condition must be bool"));
                    };
                    if let Flow::Return(v) = self.exec_block(if b { y } else { n }, env)? {
                        return Ok(Flow::Return(v));
                    }
                }
                Stmt::While(c, b) => {
                    let mut count = 0;
                    loop {
                        match self.eval(c, env)? {
                            Value::Bool(false) => break,
                            Value::Bool(true) => {}
                            _ => return Err(HertzError::new(1, 1, "while condition must be bool")),
                        }
                        count += 1;
                        if count > 1_000_000 {
                            return Err(HertzError::new(
                                1,
                                1,
                                "loop iteration limit (1000000) exceeded",
                            ));
                        }
                        if let Flow::Return(v) = self.exec_block(b, env)? {
                            return Ok(Flow::Return(v));
                        }
                    }
                }
            }
        }
        Ok(Flow::Continue)
    }
    fn eval(&mut self, e: &Expr, env: &Env) -> Result<Value, HertzError> {
        match e {
            Expr::Int(n) => Ok(Value::Int(*n)),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Str(s) => Ok(Value::Str(s.clone())),
            Expr::Var(n) => env
                .get(n)
                .cloned()
                .ok_or_else(|| HertzError::new(1, 1, format!("unknown variable '{n}'"))),
            Expr::Unary(TokenKind::Minus, x) => match self.eval(x, env)? {
                Value::Int(n) => n
                    .checked_neg()
                    .map(Value::Int)
                    .ok_or_else(|| HertzError::new(1, 1, "integer overflow")),
                _ => Err(HertzError::new(1, 1, "unary '-' requires an integer")),
            },
            Expr::Unary(_, _) => Err(HertzError::new(1, 1, "unsupported unary operator")),
            Expr::Binary(a, op, b) => {
                let x = self.eval(a, env)?;
                let y = self.eval(b, env)?;
                match (x, y, op) {
                    (Value::Int(a), Value::Int(b), TokenKind::Plus) => a
                        .checked_add(b)
                        .map(Value::Int)
                        .ok_or_else(|| HertzError::new(1, 1, "integer overflow")),
                    (Value::Int(a), Value::Int(b), TokenKind::Minus) => a
                        .checked_sub(b)
                        .map(Value::Int)
                        .ok_or_else(|| HertzError::new(1, 1, "integer overflow")),
                    (Value::Int(a), Value::Int(b), TokenKind::Star) => a
                        .checked_mul(b)
                        .map(Value::Int)
                        .ok_or_else(|| HertzError::new(1, 1, "integer overflow")),
                    (Value::Int(_), Value::Int(0), TokenKind::Slash | TokenKind::Percent) => {
                        Err(HertzError::new(1, 1, "division by zero"))
                    }
                    (Value::Int(a), Value::Int(b), TokenKind::Slash) => a
                        .checked_div(b)
                        .map(Value::Int)
                        .ok_or_else(|| HertzError::new(1, 1, "integer overflow")),
                    (Value::Int(a), Value::Int(b), TokenKind::Percent) => a
                        .checked_rem(b)
                        .map(Value::Int)
                        .ok_or_else(|| HertzError::new(1, 1, "integer overflow")),
                    (Value::Int(a), Value::Int(b), TokenKind::EqualEqual) => {
                        Ok(Value::Bool(a == b))
                    }
                    (Value::Int(a), Value::Int(b), TokenKind::BangEqual) => Ok(Value::Bool(a != b)),
                    (Value::Int(a), Value::Int(b), TokenKind::Less) => Ok(Value::Bool(a < b)),
                    (Value::Int(a), Value::Int(b), TokenKind::LessEqual) => Ok(Value::Bool(a <= b)),
                    (Value::Int(a), Value::Int(b), TokenKind::Greater) => Ok(Value::Bool(a > b)),
                    (Value::Int(a), Value::Int(b), TokenKind::GreaterEqual) => {
                        Ok(Value::Bool(a >= b))
                    }
                    (Value::Bool(a), Value::Bool(b), TokenKind::EqualEqual) => {
                        Ok(Value::Bool(a == b))
                    }
                    (Value::Bool(a), Value::Bool(b), TokenKind::BangEqual) => {
                        Ok(Value::Bool(a != b))
                    }
                    (Value::Str(a), Value::Str(b), TokenKind::Plus) => Ok(Value::Str(a + &b)),
                    (a, b, _) => Err(HertzError::new(
                        1,
                        1,
                        format!(
                            "operator is not defined for {} and {}",
                            type_name(&a.ty()),
                            type_name(&b.ty())
                        ),
                    )),
                }
            }
            Expr::Call(n, args) => {
                let mut values = vec![];
                for a in args {
                    values.push(self.eval(a, env)?);
                }
                self.call(n, values)
            }
        }
    }
}
fn type_name(t: &Type) -> &'static str {
    match t {
        Type::I32 => "i32",
        Type::I64 => "i64",
        Type::Bool => "bool",
        Type::Str => "str",
        Type::Unit => "None",
    }
}
fn display(v: &Value) -> String {
    match v {
        Value::Int(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Str(s) => s.clone(),
        Value::Unit => "None".into(),
    }
}
fn compile_and_run(source: &str) -> Result<Vec<String>, HertzError> {
    let program = Parser::new(Lexer::new(source).scan()?).parse()?;
    let functions: std::collections::HashMap<String, Function> = program
        .functions
        .into_iter()
        .map(|f| (f.name.clone(), f))
        .collect();
    let main = functions.get("main").unwrap();
    if !main.params.is_empty() {
        return Err(HertzError::new(
            main.line,
            1,
            "main must not take parameters",
        ));
    }
    let mut runtime = Runtime {
        functions: &functions,
        output: vec![],
        depth: 0,
    };
    runtime.call("main", vec![])?;
    Ok(runtime.output)
}
fn check_source(source: &str) -> Result<(), HertzError> {
    Parser::new(Lexer::new(source).scan()?).parse().map(|_| ())
}
fn valid_extension(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|v| v.eq_ignore_ascii_case("hz"))
}
fn print_error(path: &str, error: &HertzError) {
    eprintln!(
        "{path}:{}:{}: error: {}",
        error.line, error.col, error.message
    );
}
fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "help".into());
    match command.as_str() {
        "version" | "--version" | "-V" => {
            println!("hertz {VERSION}");
            ExitCode::SUCCESS
        }
        "status" => {
            println!("Hertz {VERSION}: executable interpreter prototype");
            println!(
                "Implemented: .hz lexer/parser, typed locals, functions, arithmetic, comparisons, branches, loops and print."
            );
            println!(
                "Not implemented: native code generation, modules, classes, async, Python frontend, package manager, LSP."
            );
            println!(
                "Runtime policy: no CPython embedding, linking, bundling, invocation or fallback."
            );
            ExitCode::SUCCESS
        }
        "run" | "check" => {
            let Some(path) = args.next() else {
                eprintln!("usage: hertz {command} <file.hz>");
                return ExitCode::from(2);
            };
            if args.next().is_some() || !valid_extension(&path) {
                eprintln!("usage: hertz {command} <file.hz>");
                return ExitCode::from(2);
            }
            let source = match fs::read_to_string(&path) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("{path}: error: {e}");
                    return ExitCode::from(1);
                }
            };
            let result = if command == "run" {
                compile_and_run(&source).map(|out| {
                    for line in out {
                        println!("{line}");
                    }
                })
            } else {
                check_source(&source).map(|()| println!("{path}: syntax OK"))
            };
            match result {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    print_error(&path, &e);
                    ExitCode::from(1)
                }
            }
        }
        "help" | "--help" | "-h" => {
            println!("Hertz {VERSION} — experimental typed language prototype");
            println!("Usage: hertz <command>");
            println!("  run <file.hz>    Execute a Hertz source file");
            println!("  check <file.hz>  Validate Hertz syntax");
            println!("  status           Show implemented capabilities");
            println!("  version          Show version");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("error: unknown command '{other}'");
            eprintln!("Run 'hertz help'.");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_is_prototype_version() {
        assert_eq!(VERSION, "0.0.1");
    }
    #[test]
    fn runs_typed_function() {
        assert_eq!(compile_and_run("fn main() -> i32:\n    let x: i32 = 10\n    let y: i32 = 20\n    print(x + y)\n    return 0\n").unwrap(),vec!["30"]);
    }
    #[test]
    fn runs_branches_and_loops() {
        assert_eq!(compile_and_run("fn main():\n    let x: i32 = 0\n    while x < 3:\n        print(x)\n        x = x + 1\n    if x == 3:\n        print(\"done\")\n    else:\n        print(\"bad\")\n").unwrap(),vec!["0","1","2","done"]);
    }
    #[test]
    fn calls_functions() {
        assert_eq!(compile_and_run("fn add(a: i32, b: i32) -> i32:\n    return a + b\nfn main():\n    print(add(5, 7))\n").unwrap(),vec!["12"]);
    }
    #[test]
    fn rejects_unknown_variables() {
        assert!(
            compile_and_run("fn main():\n    print(missing)\n")
                .unwrap_err()
                .message
                .contains("unknown variable")
        );
    }
    #[test]
    fn rejects_type_mismatch() {
        assert!(
            compile_and_run("fn main():\n    let x: bool = 42\n")
                .unwrap_err()
                .message
                .contains("type mismatch")
        );
    }
    #[test]
    fn detects_division_by_zero() {
        assert!(
            compile_and_run("fn main():\n    let x: i32 = 1 / 0\n")
                .unwrap_err()
                .message
                .contains("division by zero")
        );
    }
    #[test]
    fn detects_missing_main() {
        assert!(
            check_source("fn work():\n    print(1)\n")
                .unwrap_err()
                .message
                .contains("main")
        );
    }
}
