//! Strict static type checker over the compiler's typed-front-end IR.
//!
//! The AST-to-HIR lowering pass is intentionally separate. This crate rejects
//! unsupported or unresolved types instead of silently introducing `Any`.

use hertz_diagnostics::{Diagnostic as SharedDiagnostic, SourceSpan};
use hertz_parser::ast::{
    CallArgument, Constant, Expr as SourceExpr, ParameterKind, Stmt as SourceStmt,
};
use hertz_types::Type;
use std::collections::{BTreeMap, BTreeSet};

pub mod classes;
pub mod module_graph;
mod ownership;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Module {
    pub functions: Vec<Function>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Function {
    pub name: String,
    pub parameters: Vec<Parameter>,
    pub returns: Type,
    pub body: Vec<Statement>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub ty: Type,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Statement {
    Let {
        name: String,
        annotation: Type,
        value: Expression,
    },
    Assign {
        name: String,
        value: Expression,
    },
    Return(Option<Expression>),
    Expression(Expression),
    If {
        condition: Expression,
        then_body: Vec<Statement>,
        else_body: Vec<Statement>,
    },
    While {
        condition: Expression,
        body: Vec<Statement>,
    },
    Pass,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Expression {
    /// Create a shared or mutable reference to a named owner binding.
    Borrow {
        name: String,
        mutable: bool,
    },
    /// Access the referent through a live shared or mutable reference.
    Dereference(Box<Self>),
    None,
    Bool(bool),
    Int(i64),
    Float(u64),
    Str(String),
    Name(String),
    Binary {
        op: BinaryOperator,
        left: Box<Self>,
        right: Box<Self>,
    },
    Unary {
        op: UnaryOperator,
        value: Box<Self>,
    },
    Compare {
        op: Comparison,
        left: Box<Self>,
        right: Box<Self>,
    },
    Boolean {
        op: BooleanOperator,
        values: Vec<Self>,
    },
    Call {
        function: String,
        arguments: Vec<Self>,
    },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    FloorDivide,
    Modulo,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnaryOperator {
    Positive,
    Negative,
    Not,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Comparison {
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BooleanOperator {
    And,
    Or,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub function: String,
    pub message: String,
    pub code: &'static str,
    pub span: Option<SourceSpan>,
}

impl Diagnostic {
    fn new(function: impl Into<String>, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            function: function.into(),
            message: message.into(),
            code,
            span: None,
        }
    }
    #[must_use]
    pub fn into_shared(self, source: Option<&str>) -> SharedDiagnostic {
        let diagnostic = SharedDiagnostic::error(self.code, self.message);
        match (source, self.span) {
            (Some(name), Some(span)) => diagnostic.at(name, span),
            _ => diagnostic,
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedModule {
    pub functions: BTreeMap<String, FunctionSignature>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionSignature {
    pub parameters: Vec<Type>,
    pub returns: Type,
}

/// Type-check a module, including function calls, assignments and branch joins.
///
/// # Errors
/// Returns all static type and name-resolution diagnostics. A module is only
/// accepted when every checked expression has a resolved Hertz type.
pub fn check_module(module: &Module) -> Result<CheckedModule, Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    let mut signatures = BTreeMap::new();
    for function in &module.functions {
        if signatures.contains_key(&function.name) {
            diagnostics.push(Diagnostic::new(
                function.name.clone(),
                "HRT2001",
                "duplicate function declaration",
            ));
            continue;
        }
        let mut names = BTreeSet::new();
        for parameter in &function.parameters {
            if !names.insert(&parameter.name) {
                diagnostics.push(Diagnostic::new(
                    function.name.clone(),
                    "HRT2002",
                    format!("duplicate parameter '{}'", parameter.name),
                ));
            }
        }
        signatures.insert(
            function.name.clone(),
            FunctionSignature {
                parameters: function.parameters.iter().map(|p| p.ty.clone()).collect(),
                returns: function.returns.clone(),
            },
        );
    }

    for function in &module.functions {
        let mut checker = FunctionChecker {
            function: &function.name,
            expected_return: &function.returns,
            signatures: &signatures,
            diagnostics: &mut diagnostics,
            scopes: vec![
                function
                    .parameters
                    .iter()
                    .map(|p| (p.name.clone(), p.ty.clone()))
                    .collect(),
            ],
        };
        let returns_on_all_paths = checker.check_block(&function.body);
        if function.returns != Type::None && !returns_on_all_paths {
            checker.error(format!(
                "not all control-flow paths return {}; function can reach its end",
                function.returns
            ));
        }
    }

    if diagnostics.is_empty() {
        diagnostics.extend(ownership::check_module(module));
    }
    if diagnostics.is_empty() {
        Ok(CheckedModule {
            functions: signatures,
        })
    } else {
        Err(diagnostics)
    }
}

/// Type-check Python-syntax source and attach function-level source locations
/// to diagnostics emitted by the current typed semantic checker.
///
/// The current semantic IR does not yet preserve per-expression spans. Until
/// that representation is upgraded, function ranges provide a truthful coarse
/// location instead of presenting unlocated semantic errors.
///
/// # Errors
/// Returns parser, lowering or type-checking diagnostics.
pub fn check_source(source: &str) -> Result<CheckedModule, Vec<Diagnostic>> {
    hertz_parser::parse_module_ast_with_diagnostics(source).map_err(|items| {
        items
            .into_iter()
            .map(|item| Diagnostic {
                function: "<module>".into(),
                message: format!("syntax error: {}", item.message),
                code: item.code,
                span: Some(SourceSpan::new(
                    item.start_byte,
                    item.end_byte,
                    item.line,
                    item.column,
                    item.end_line,
                    item.end_column,
                )),
            })
            .collect::<Vec<_>>()
    })?;
    classes::analyze_class_declarations(source).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| Diagnostic::new(error.class, error.code, error.message))
            .collect::<Vec<_>>()
    })?;
    let module = lower_source_impl(source, true)?;
    match check_module(&module) {
        Ok(checked) => Ok(checked),
        Err(mut diagnostics) => {
            let parsed =
                hertz_parser::parse_module_ast_with_diagnostics(source).map_err(|items| {
                    items
                        .into_iter()
                        .map(|item| Diagnostic {
                            function: "<module>".into(),
                            message: format!("syntax error: {}", item.message),
                            code: item.code,
                            span: Some(SourceSpan::new(
                                item.start_byte,
                                item.end_byte,
                                item.line,
                                item.column,
                                item.end_line,
                                item.end_column,
                            )),
                        })
                        .collect::<Vec<_>>()
                })?;
            let function_spans = parsed
                .body
                .iter()
                .filter_map(|statement| {
                    let SourceStmt::FunctionDef(function) = statement else {
                        return None;
                    };
                    Some((
                        function.name.clone(),
                        source_span_from_offsets(source, function.span.start, function.span.end),
                    ))
                })
                .collect::<BTreeMap<_, _>>();
            for diagnostic in &mut diagnostics {
                if diagnostic.span.is_none() {
                    diagnostic.span = function_spans.get(&diagnostic.function).copied();
                }
            }
            Err(diagnostics)
        }
    }
}

struct FunctionChecker<'a> {
    function: &'a str,
    expected_return: &'a Type,
    signatures: &'a BTreeMap<String, FunctionSignature>,
    diagnostics: &'a mut Vec<Diagnostic>,
    scopes: Vec<BTreeMap<String, Type>>,
}
impl FunctionChecker<'_> {
    fn error(&mut self, message: String) {
        self.diagnostics
            .push(Diagnostic::new(self.function, "HRT2003", message));
    }
    fn lookup(&self, name: &str) -> Option<&Type> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }
    fn check_block(&mut self, body: &[Statement]) -> bool {
        let mut returns_on_all_paths = false;
        for statement in body {
            if returns_on_all_paths {
                self.error("unreachable statement after unconditional return".into());
                continue;
            }
            returns_on_all_paths = self.check_statement(statement);
        }
        returns_on_all_paths
    }
    #[allow(clippy::too_many_lines)]
    fn check_statement(&mut self, statement: &Statement) -> bool {
        match statement {
            Statement::Let {
                name,
                annotation,
                value,
            } => {
                let actual = self.check_expression(value);
                let valid_reference_init =
                    matches!(value, Expression::Borrow { .. } | Expression::Name(_))
                        && matches!(actual, Type::Borrow(_) | Type::MutableBorrow(_))
                        && annotation.accepts(&actual);
                if matches!(annotation, Type::Borrow(_) | Type::MutableBorrow(_))
                    && !valid_reference_init
                {
                    self.error(format!("reference local '{name}' must be initialized with a matching explicit borrow expression"));
                } else if !annotation.accepts(&actual) {
                    self.error(format!(
                        "variable '{name}' is annotated {annotation} but receives {actual}"
                    ));
                }
                let scope = self.scopes.last_mut().expect("function scope exists");
                if scope.contains_key(name) {
                    self.error(format!(
                        "variable '{name}' is already declared in this scope"
                    ));
                } else {
                    scope.insert(name.clone(), annotation.clone());
                }
                false
            }
            Statement::Assign { name, value } => {
                let actual = self.check_expression(value);
                match self.lookup(name).cloned() {
                    Some(expected) if !expected.accepts(&actual) => self.error(format!(
                        "cannot assign {actual} to '{name}' of type {expected}"
                    )),
                    Some(_) => {}
                    None => self.error(format!("assignment to undeclared variable '{name}'")),
                }
                false
            }
            Statement::Return(value) => {
                let actual = value
                    .as_ref()
                    .map_or(Type::None, |v| self.check_expression(v));
                if matches!(actual, Type::Borrow(_) | Type::MutableBorrow(_)) {
                    self.error("returning borrowed references is not supported until reference escape analysis is implemented".into());
                }
                if !self.expected_return.accepts(&actual) {
                    self.error(format!(
                        "return type mismatch: expected {}, got {actual}",
                        self.expected_return
                    ));
                }
                true
            }
            Statement::Expression(value) => {
                self.check_expression(value);
                false
            }
            Statement::If {
                condition,
                then_body,
                else_body,
            } => {
                let condition_type = self.check_expression(condition);
                if !condition_type.is_condition() && condition_type != Type::Any {
                    self.error(format!("if condition must be bool, got {condition_type}"));
                }
                let before = self.scopes.last().cloned().unwrap_or_default();
                self.scopes.push(before.clone());
                let then_returns = self.check_block(then_body);
                let then_scope = self.scopes.pop().unwrap_or_default();
                self.scopes.push(before.clone());
                let else_returns = self.check_block(else_body);
                let else_scope = self.scopes.pop().unwrap_or_default();
                let joined = before
                    .into_keys()
                    .filter_map(|name| {
                        let left = then_scope.get(&name)?;
                        let right = else_scope.get(&name)?;
                        Type::common_type(left, right).map(|joined| (name, joined))
                    })
                    .collect();
                *self.scopes.last_mut().expect("function scope exists") = joined;
                then_returns && else_returns
            }
            Statement::While { condition, body } => {
                let condition_type = self.check_expression(condition);
                if !condition_type.is_condition() && condition_type != Type::Any {
                    self.error(format!(
                        "while condition must be bool, got {condition_type}"
                    ));
                }
                let before = self.scopes.last().cloned().unwrap_or_default();
                self.scopes.push(before);
                self.check_block(body);
                self.scopes.pop();
                false
            }
            Statement::Pass => false,
        }
    }
    #[allow(clippy::too_many_lines)]
    fn check_expression(&mut self, expression: &Expression) -> Type {
        match expression {
            Expression::Borrow { name, mutable } => {
                let Some(referent) = self.lookup(name).cloned() else {
                    self.error(format!("cannot borrow unknown owner '{name}'"));
                    return Type::Error;
                };
                let target = match referent {
                    Type::Borrow(_) if *mutable => {
                        self.error(
                            "cannot create a mutable reborrow from a shared reference".into(),
                        );
                        return Type::Error;
                    }
                    Type::Borrow(inner) | Type::MutableBorrow(inner) => *inner,
                    other => other,
                };
                if *mutable {
                    Type::MutableBorrow(Box::new(target))
                } else {
                    Type::Borrow(Box::new(target))
                }
            }
            Expression::Dereference(reference) => match self.check_expression(reference) {
                Type::Borrow(inner) | Type::MutableBorrow(inner) => *inner,
                Type::Error => Type::Error,
                other => {
                    self.error(format!(
                        "deref expects Borrow[T] or MutableBorrow[T], got {other}"
                    ));
                    Type::Error
                }
            },
            Expression::None => Type::None,
            Expression::Bool(_) => Type::Bool,
            Expression::Int(_) => Type::Int,
            Expression::Float(_) => Type::Float,
            Expression::Str(_) => Type::Str,
            Expression::Name(name) => self.lookup(name).cloned().unwrap_or_else(|| {
                self.error(format!("unknown variable '{name}'"));
                Type::Error
            }),
            Expression::Binary { op, left, right } => {
                let lhs = self.check_expression(left);
                let rhs = self.check_expression(right);
                if lhs == Type::Error || rhs == Type::Error {
                    return Type::Error;
                }
                if lhs == Type::Any || rhs == Type::Any {
                    return Type::Any;
                }
                if lhs == rhs && matches!(lhs, Type::Int | Type::Float) {
                    return if *op == BinaryOperator::Divide {
                        Type::Float
                    } else {
                        lhs
                    };
                }
                if *op == BinaryOperator::Add && lhs == Type::Str && rhs == Type::Str {
                    return Type::Str;
                }
                self.error(format!(
                    "operator {op:?} does not accept operands {lhs} and {rhs}"
                ));
                Type::Error
            }
            Expression::Unary { op, value } => {
                let ty = self.check_expression(value);
                match op {
                    UnaryOperator::Not if ty == Type::Any || ty == Type::Bool => Type::Bool,
                    _ if ty == Type::Any => Type::Any,
                    UnaryOperator::Positive | UnaryOperator::Negative
                        if matches!(ty, Type::Int | Type::Float) =>
                    {
                        ty
                    }
                    _ if ty == Type::Error => Type::Error,
                    _ => {
                        self.error(format!("unary operator {op:?} does not accept {ty}"));
                        Type::Error
                    }
                }
            }
            Expression::Compare { left, right, .. } => {
                let lhs = self.check_expression(left);
                let rhs = self.check_expression(right);
                if lhs == Type::Error || rhs == Type::Error {
                    Type::Error
                } else if lhs == Type::Any
                    || rhs == Type::Any
                    || (lhs == rhs
                        && matches!(lhs, Type::Int | Type::Float | Type::Bool | Type::Str))
                {
                    Type::Bool
                } else {
                    self.error(format!("cannot compare {lhs} with {rhs}"));
                    Type::Error
                }
            }
            Expression::Boolean { values, .. } => {
                let mut invalid = false;
                for value in values {
                    let ty = self.check_expression(value);
                    if ty != Type::Bool && ty != Type::Any && ty != Type::Error {
                        self.error(format!("boolean operands must be bool, got {ty}"));
                        invalid = true;
                    }
                }
                if invalid { Type::Error } else { Type::Bool }
            }
            Expression::Call {
                function,
                arguments,
            } => {
                let actual = arguments
                    .iter()
                    .map(|argument| self.check_expression(argument))
                    .collect::<Vec<_>>();
                if function == "print" {
                    for argument in &actual {
                        if !matches!(
                            argument,
                            Type::Int
                                | Type::Float
                                | Type::Bool
                                | Type::Str
                                | Type::Borrow(_)
                                | Type::MutableBorrow(_)
                                | Type::Any
                                | Type::Error
                        ) {
                            self.error(format!("print does not support values of type {argument}"));
                        }
                    }
                    return Type::None;
                }
                if matches!(function.as_str(), "str" | "int" | "float" | "bool") {
                    if actual.len() != 1 {
                        self.error(format!("builtin '{function}' expects exactly one argument"));
                        return Type::Error;
                    }
                    let input = &actual[0];
                    if !matches!(
                        input,
                        Type::Int | Type::Float | Type::Bool | Type::Str | Type::Any | Type::Error
                    ) {
                        self.error(format!("builtin '{function}' cannot convert {input}"));
                        return Type::Error;
                    }
                    return match function.as_str() {
                        "str" => Type::Str,
                        "int" => Type::Int,
                        "float" => Type::Float,
                        "bool" => Type::Bool,
                        _ => unreachable!(),
                    };
                }
                let Some(signature) = self.signatures.get(function) else {
                    self.error(format!("unknown function '{function}'"));
                    return Type::Error;
                };
                let signature = signature.clone();
                if actual.len() != signature.parameters.len() {
                    self.error(format!(
                        "function '{function}' expects {} arguments, got {}",
                        signature.parameters.len(),
                        actual.len()
                    ));
                }
                for (index, (got, expected)) in actual.iter().zip(&signature.parameters).enumerate()
                {
                    if !expected.accepts(got) {
                        self.error(format!(
                            "argument {} to '{function}' expects {expected}, got {got}",
                            index + 1
                        ));
                    }
                }
                signature.returns
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parameter(name: &str, ty: Type) -> Parameter {
        Parameter {
            name: name.into(),
            ty,
        }
    }
    #[test]
    fn parses_typed_dictionary_annotations_with_key_and_value_types() {
        let source = "def identity(values: dict[str, int]) -> dict[str, int]:\n    return values\n";
        let module = lower_source(source).expect("dict annotation should lower");
        assert_eq!(
            module.functions[0].parameters[0].ty,
            Type::Dict(Box::new(Type::Str), Box::new(Type::Int))
        );
        assert_eq!(
            module.functions[0].returns,
            Type::Dict(Box::new(Type::Str), Box::new(Type::Int))
        );
        assert!(check_module(&module).is_ok());
    }

    #[test]
    fn any_is_assignable_to_and_from_concrete_function_signatures() {
        let source = "def dynamic(value: Any) -> Any:\n    return value\n\ndef typed(value: int) -> int:\n    return value\n\ndef main() -> int:\n    first: int = typed(dynamic(1))\n    second: Any = typed(first)\n    return second\n";
        assert!(check_source(source).is_ok());
    }

    #[test]
    fn accepts_explicit_any_and_propagates_it_through_inferred_locals() {
        let source = "def echo(value: Any) -> Any:\n    result = value + 1\n    return result\n";
        assert!(check_source(source).is_ok());
    }

    #[test]
    fn infers_local_scalar_types_but_keeps_assignments_strict() {
        let valid = "def main() -> int:\n    count = 40 + 2\n    return count\n";
        assert!(check_source(valid).is_ok());

        let invalid = "def main() -> int:\n    count = 42\n    count = 'wrong'\n    return count\n";
        let diagnostics =
            check_source(invalid).expect_err("inferred local type must remain strict");
        assert!(
            diagnostics
                .iter()
                .any(|item| item.message.contains("cannot assign str"))
        );
    }

    #[test]
    fn any_logical_negation_returns_bool_and_boolean_ops_propagate_any() {
        let source = "def invert(value: Any) -> bool:\n    return not value\n\ndef combine(value: Any, enabled: bool) -> Any:\n    return value and enabled\n";
        assert!(check_source(source).is_ok());
    }

    #[test]
    fn object_is_safe_top_type_not_dynamic_any() {
        let valid = "def identity(value: object) -> object:\n    return value\n";
        assert!(check_source(valid).is_ok());

        let invalid = "def unsafe(value: object) -> int:\n    return value\n";
        let diagnostics =
            check_source(invalid).expect_err("object must not be implicitly narrowed");
        assert!(
            diagnostics
                .iter()
                .any(|item| item.message.contains("expected int, got object"))
        );
    }

    #[test]
    fn rejects_uninferable_local_without_annotation() {
        let source = "def main() -> int:\n    result = make_value()\n    return 0\n";
        let diagnostics =
            check_source(source).expect_err("unknown call result must not become Any");
        assert!(diagnostics.iter().any(|item| item.code == "HRT2103"));
    }

    #[test]
    fn accepts_typed_function_calls_and_returns() {
        let module = Module {
            functions: vec![
                Function {
                    name: "add".into(),
                    parameters: vec![parameter("a", Type::Int), parameter("b", Type::Int)],
                    returns: Type::Int,
                    body: vec![Statement::Return(Some(Expression::Binary {
                        op: BinaryOperator::Add,
                        left: Box::new(Expression::Name("a".into())),
                        right: Box::new(Expression::Name("b".into())),
                    }))],
                },
                Function {
                    name: "main".into(),
                    parameters: vec![],
                    returns: Type::None,
                    body: vec![
                        Statement::Let {
                            name: "answer".into(),
                            annotation: Type::Int,
                            value: Expression::Call {
                                function: "add".into(),
                                arguments: vec![Expression::Int(20), Expression::Int(22)],
                            },
                        },
                        Statement::Return(None),
                    ],
                },
            ],
        };
        assert!(check_module(&module).is_ok());
    }
    #[test]
    fn requires_returns_on_every_if_else_path() {
        let complete = Module {
            functions: vec![Function {
                name: "choose".into(),
                parameters: vec![parameter("flag", Type::Bool)],
                returns: Type::Int,
                body: vec![Statement::If {
                    condition: Expression::Name("flag".into()),
                    then_body: vec![Statement::Return(Some(Expression::Int(1)))],
                    else_body: vec![Statement::Return(Some(Expression::Int(0)))],
                }],
            }],
        };
        assert!(check_module(&complete).is_ok());

        let incomplete = Module {
            functions: vec![Function {
                name: "partial".into(),
                parameters: vec![parameter("flag", Type::Bool)],
                returns: Type::Int,
                body: vec![Statement::If {
                    condition: Expression::Name("flag".into()),
                    then_body: vec![Statement::Return(Some(Expression::Int(1)))],
                    else_body: vec![],
                }],
            }],
        };
        let errors = check_module(&incomplete).expect_err("missing return path must be rejected");
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("not all control-flow paths return"))
        );
    }

    #[test]
    fn integer_true_division_produces_float_type() {
        let module = Module {
            functions: vec![Function {
                name: "divide".into(),
                parameters: vec![parameter("left", Type::Int), parameter("right", Type::Int)],
                returns: Type::Float,
                body: vec![Statement::Return(Some(Expression::Binary {
                    op: BinaryOperator::Divide,
                    left: Box::new(Expression::Name("left".into())),
                    right: Box::new(Expression::Name("right".into())),
                }))],
            }],
        };
        assert!(check_module(&module).is_ok());
    }

    #[test]
    fn rejects_mismatched_argument_and_assignment_types() {
        let module = Module {
            functions: vec![
                Function {
                    name: "echo".into(),
                    parameters: vec![parameter("value", Type::Int)],
                    returns: Type::Int,
                    body: vec![Statement::Return(Some(Expression::Name("value".into())))],
                },
                Function {
                    name: "main".into(),
                    parameters: vec![],
                    returns: Type::None,
                    body: vec![Statement::Let {
                        name: "result".into(),
                        annotation: Type::Str,
                        value: Expression::Call {
                            function: "echo".into(),
                            arguments: vec![Expression::Str("wrong".into())],
                        },
                    }],
                },
            ],
        };
        let errors = check_module(&module).expect_err("types must be rejected");
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("expects int"))
        );
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("annotated str"))
        );
    }
}

/// Parse Hertz source with the Hertz-owned parser and lower the selected
/// statically typed language profile into semantic IR.
///
/// # Errors
/// Returns syntax or semantic-lowering diagnostics for unsupported constructs.
#[allow(clippy::too_many_lines)]
pub fn lower_source(source: &str) -> Result<Module, Vec<Diagnostic>> {
    lower_source_impl(source, false)
}

#[allow(clippy::too_many_lines)]
fn lower_source_impl(
    source: &str,
    allow_class_declarations: bool,
) -> Result<Module, Vec<Diagnostic>> {
    let parsed = hertz_parser::parse_module_ast_with_diagnostics(source).map_err(|items| {
        items
            .into_iter()
            .map(|item| Diagnostic {
                function: "<module>".into(),
                message: format!("syntax error: {}", item.message),
                code: item.code,
                span: Some(SourceSpan::new(
                    item.start_byte,
                    item.end_byte,
                    item.line,
                    item.column,
                    item.end_line,
                    item.end_column,
                )),
            })
            .collect::<Vec<_>>()
    })?;

    let class_names = parsed
        .body
        .iter()
        .filter_map(|statement| match statement {
            SourceStmt::ClassDef(class) => Some(class.name.clone()),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    let mut diagnostics = Vec::new();
    let mut functions = Vec::new();
    for statement in &parsed.body {
        if allow_class_declarations && matches!(statement, SourceStmt::ClassDef(_)) {
            continue;
        }
        let SourceStmt::FunctionDef(function) = statement else {
            diagnostics.push(Diagnostic::new(
                "<module>",
                "HRT2100",
                format!(
                    "module statement {statement:?} is not supported by the typed Hertz subset"
                ),
            ));
            continue;
        };

        if function.is_async
            || !function.decorators.is_empty()
            || !function.type_parameters.is_empty()
            || function.parameters.iter().any(|parameter| {
                parameter.default.is_some()
                    || !matches!(parameter.kind, ParameterKind::PositionalOrKeyword)
            })
        {
            diagnostics.push(Diagnostic::new(
                function.name.clone(),
                "HRT2101",
                "async, decorated, generic, default, positional-only, variadic and keyword-only functions are not supported by the current typed subset",
            ));
            continue;
        }

        let mut parameters = Vec::new();
        for parameter in &function.parameters {
            match parameter
                .annotation
                .as_ref()
                .and_then(|annotation| annotation_type_with_classes(annotation, &class_names))
            {
                Some(ty) => parameters.push(Parameter {
                    name: parameter.name.clone(),
                    ty,
                }),
                None => diagnostics.push(Diagnostic::new(
                    function.name.clone(),
                    "HRT2102",
                    format!(
                        "parameter '{}' requires a supported explicit type annotation",
                        parameter.name
                    ),
                )),
            }
        }
        let Some(returns) = function
            .returns
            .as_ref()
            .and_then(|annotation| annotation_type_with_classes(annotation, &class_names))
        else {
            diagnostics.push(Diagnostic::new(
                function.name.clone(),
                "HRT2102",
                "function requires an explicit supported return annotation",
            ));
            continue;
        };

        let mut known_variables = parameters
            .iter()
            .map(|parameter| (parameter.name.clone(), parameter.ty.clone()))
            .collect::<BTreeMap<_, _>>();
        let body = lower_statements(
            &function.body,
            &function.name,
            &mut known_variables,
            &class_names,
            &mut diagnostics,
        );
        functions.push(Function {
            name: function.name.clone(),
            parameters,
            returns,
            body,
        });
    }

    if diagnostics.is_empty() {
        Ok(Module { functions })
    } else {
        let function_spans = parsed
            .body
            .iter()
            .filter_map(|statement| {
                let SourceStmt::FunctionDef(function) = statement else {
                    return None;
                };
                Some((
                    function.name.clone(),
                    source_span_from_offsets(source, function.span.start, function.span.end),
                ))
            })
            .collect::<BTreeMap<_, _>>();
        for diagnostic in &mut diagnostics {
            if diagnostic.span.is_none() {
                diagnostic.span = function_spans.get(&diagnostic.function).copied();
            }
        }
        Err(diagnostics)
    }
}

fn source_span_from_offsets(source: &str, start: u32, end: u32) -> SourceSpan {
    fn line_column(source: &str, offset: u32) -> (usize, usize) {
        let offset = (offset as usize).min(source.len());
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
    let (line, column) = line_column(source, start);
    let (end_line, end_column) = line_column(source, end);
    SourceSpan::new(start, end, line, column, end_line, end_column)
}

fn annotation_type(expression: &SourceExpr) -> Option<Type> {
    match expression {
        SourceExpr::Name(name) => Type::from_builtin_name(name),
        SourceExpr::Constant(Constant::None) => Some(Type::None),
        SourceExpr::Subscript { value, slice } => {
            let SourceExpr::Name(constructor) = value.as_ref() else {
                return None;
            };
            if constructor == "dict" {
                let SourceExpr::Tuple(items) = slice.as_ref() else {
                    return None;
                };
                if items.len() != 2 {
                    return None;
                }
                return Some(Type::Dict(
                    Box::new(annotation_type(&items[0])?),
                    Box::new(annotation_type(&items[1])?),
                ));
            }
            let inner = annotation_type(slice)?;
            match constructor.as_str() {
                "Borrow" => Some(Type::Borrow(Box::new(inner))),
                "MutableBorrow" => Some(Type::MutableBorrow(Box::new(inner))),
                "list" => Some(Type::List(Box::new(inner))),
                "set" => Some(Type::Set(Box::new(inner))),
                _ => None,
            }
        }
        _ => None,
    }
}

fn annotation_type_with_classes(
    expression: &SourceExpr,
    class_names: &BTreeSet<String>,
) -> Option<Type> {
    match expression {
        SourceExpr::Name(name) if class_names.contains(name) => Some(Type::Named(name.clone())),
        SourceExpr::Subscript { value, slice } => {
            let SourceExpr::Name(constructor) = value.as_ref() else {
                return None;
            };
            if constructor == "dict" {
                let SourceExpr::Tuple(items) = slice.as_ref() else {
                    return None;
                };
                if items.len() != 2 {
                    return None;
                }
                return Some(Type::Dict(
                    Box::new(annotation_type_with_classes(&items[0], class_names)?),
                    Box::new(annotation_type_with_classes(&items[1], class_names)?),
                ));
            }
            let inner = annotation_type_with_classes(slice, class_names)?;
            match constructor.as_str() {
                "Borrow" => Some(Type::Borrow(Box::new(inner))),
                "MutableBorrow" => Some(Type::MutableBorrow(Box::new(inner))),
                "list" => Some(Type::List(Box::new(inner))),
                "set" => Some(Type::Set(Box::new(inner))),
                _ => None,
            }
        }
        _ => annotation_type(expression),
    }
}

fn parse_integer_literal(value: &str) -> Option<i64> {
    let normalized = value.replace('_', "");
    if let Some(value) = normalized
        .strip_prefix("0x")
        .or_else(|| normalized.strip_prefix("0X"))
    {
        i64::from_str_radix(value, 16).ok()
    } else if let Some(value) = normalized
        .strip_prefix("0o")
        .or_else(|| normalized.strip_prefix("0O"))
    {
        i64::from_str_radix(value, 8).ok()
    } else if let Some(value) = normalized
        .strip_prefix("0b")
        .or_else(|| normalized.strip_prefix("0B"))
    {
        i64::from_str_radix(value, 2).ok()
    } else {
        normalized.parse().ok()
    }
}

fn infer_expression_type(
    expression: &SourceExpr,
    variables: &BTreeMap<String, Type>,
) -> Option<Type> {
    match expression {
        SourceExpr::Constant(Constant::None) => Some(Type::None),
        SourceExpr::Constant(Constant::Bool(_)) | SourceExpr::Compare { .. } => Some(Type::Bool),
        SourceExpr::Constant(Constant::Integer(value)) => {
            parse_integer_literal(value).map(|_| Type::Int)
        }
        SourceExpr::Constant(Constant::Float(_)) => Some(Type::Float),
        SourceExpr::Constant(Constant::String(_)) => Some(Type::Str),
        SourceExpr::Name(name) => variables.get(name).cloned(),
        SourceExpr::Binary {
            left,
            operator,
            right,
        } => {
            let left = infer_expression_type(left, variables)?;
            let right = infer_expression_type(right, variables)?;
            if left == Type::Any || right == Type::Any {
                return Some(Type::Any);
            }
            if left == right && matches!(left, Type::Int | Type::Float) {
                return Some(if operator == "/" { Type::Float } else { left });
            }
            if operator == "+" && left == Type::Str && right == Type::Str {
                return Some(Type::Str);
            }
            None
        }
        SourceExpr::Unary { operator, operand } => {
            let value = infer_expression_type(operand, variables)?;
            match operator.as_str() {
                "+" | "-" if matches!(value, Type::Int | Type::Float | Type::Any) => Some(value),
                "not" if value == Type::Bool || value == Type::Any => Some(Type::Bool),
                _ => None,
            }
        }
        SourceExpr::Boolean { values, .. } => {
            let types = values
                .iter()
                .map(|value| infer_expression_type(value, variables))
                .collect::<Option<Vec<_>>>()?;
            if types.contains(&Type::Any) {
                Some(Type::Any)
            } else if types.iter().all(|ty| *ty == Type::Bool) {
                Some(Type::Bool)
            } else {
                None
            }
        }
        _ => None,
    }
}

#[allow(clippy::too_many_lines)]
fn lower_statements(
    statements: &[SourceStmt],
    function: &str,
    known_variables: &mut BTreeMap<String, Type>,
    class_names: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<Statement> {
    let mut lowered = Vec::new();
    for statement in statements {
        match statement {
            SourceStmt::AnnAssign {
                target,
                annotation,
                value,
                ..
            } => {
                let SourceExpr::Name(name) = target else {
                    diagnostics.push(Diagnostic::new(
                        function,
                        "HRT2102",
                        "annotated assignment target must be a local name",
                    ));
                    continue;
                };
                let Some(annotation) = annotation_type_with_classes(annotation, class_names) else {
                    diagnostics.push(Diagnostic::new(
                        function,
                        "HRT2102",
                        format!("unsupported annotation for '{name}'"),
                    ));
                    continue;
                };
                let Some(value) = value else {
                    diagnostics.push(Diagnostic::new(
                        function,
                        "HRT2102",
                        format!("local '{name}' must be initialized at declaration"),
                    ));
                    continue;
                };
                if let Some(value) = lower_expression(value, function, diagnostics) {
                    known_variables.insert(name.clone(), annotation.clone());
                    lowered.push(Statement::Let {
                        name: name.clone(),
                        annotation,
                        value,
                    });
                }
            }
            SourceStmt::Assign { targets, value, .. } => {
                if targets.len() != 1 {
                    diagnostics.push(Diagnostic::new(
                        function,
                        "HRT2102",
                        "chained and multiple assignment targets are not supported",
                    ));
                    continue;
                }
                let SourceExpr::Name(name) = &targets[0] else {
                    diagnostics.push(Diagnostic::new(
                        function,
                        "HRT2102",
                        "assignment target must be a local name",
                    ));
                    continue;
                };
                if let Some(value_ir) = lower_expression(value, function, diagnostics) {
                    if known_variables.contains_key(name) {
                        lowered.push(Statement::Assign {
                            name: name.clone(),
                            value: value_ir,
                        });
                    } else if let Some(inferred) = infer_expression_type(value, known_variables) {
                        known_variables.insert(name.clone(), inferred.clone());
                        lowered.push(Statement::Let {
                            name: name.clone(),
                            annotation: inferred,
                            value: value_ir,
                        });
                    } else {
                        diagnostics.push(Diagnostic::new(
                            function,
                            "HRT2103",
                            format!("cannot infer a static type for local '{name}'; add an explicit annotation"),
                        ));
                    }
                }
            }
            SourceStmt::Return(value) => {
                let value_ir = value
                    .as_ref()
                    .and_then(|value| lower_expression(value, function, diagnostics));
                if value.is_none() || value_ir.is_some() {
                    lowered.push(Statement::Return(value_ir));
                }
            }
            SourceStmt::Expr(value) => {
                if let Some(value) = lower_expression(value, function, diagnostics) {
                    lowered.push(Statement::Expression(value));
                }
            }
            SourceStmt::If {
                test,
                body,
                else_body,
            } => {
                let Some(condition) = lower_expression(test, function, diagnostics) else {
                    continue;
                };
                let mut then_variables = known_variables.clone();
                let then_body = lower_statements(
                    body,
                    function,
                    &mut then_variables,
                    class_names,
                    diagnostics,
                );
                let mut else_variables = known_variables.clone();
                let else_body = lower_statements(
                    else_body,
                    function,
                    &mut else_variables,
                    class_names,
                    diagnostics,
                );
                for (name, ty) in &then_variables {
                    if else_variables.get(name) == Some(ty) {
                        known_variables.insert(name.clone(), ty.clone());
                    }
                }
                lowered.push(Statement::If {
                    condition,
                    then_body,
                    else_body,
                });
            }
            SourceStmt::While {
                test,
                body,
                else_body,
            } => {
                if !else_body.is_empty() {
                    diagnostics.push(Diagnostic::new(
                        function,
                        "HRT2102",
                        "while-else is not supported",
                    ));
                }
                let Some(condition) = lower_expression(test, function, diagnostics) else {
                    continue;
                };
                let mut loop_variables = known_variables.clone();
                let body = lower_statements(
                    body,
                    function,
                    &mut loop_variables,
                    class_names,
                    diagnostics,
                );
                lowered.push(Statement::While { condition, body });
            }
            SourceStmt::Pass => lowered.push(Statement::Pass),
            other => diagnostics.push(Diagnostic::new(
                function,
                "HRT2102",
                format!("statement {other:?} is not supported by the current typed Hertz subset"),
            )),
        }
    }
    lowered
}

#[allow(clippy::too_many_lines)]
fn lower_expression(
    expression: &SourceExpr,
    function: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<Expression> {
    let unsupported = || {
        Diagnostic::new(
            function,
            "HRT2102",
            format!("expression {expression:?} is not supported by the current typed Hertz subset"),
        )
    };
    match expression {
        SourceExpr::Constant(Constant::None) => Some(Expression::None),
        SourceExpr::Constant(Constant::Bool(value)) => Some(Expression::Bool(*value)),
        SourceExpr::Constant(Constant::Integer(value)) => {
            if let Some(value) = parse_integer_literal(value) {
                Some(Expression::Int(value))
            } else {
                diagnostics.push(Diagnostic::new(
                    function,
                    "HRT2102",
                    "integer literal exceeds the signed 64-bit Hertz int range",
                ));
                None
            }
        }
        SourceExpr::Constant(Constant::Float(value)) => {
            if let Ok(value) = value.parse::<f64>() {
                Some(Expression::Float(value.to_bits()))
            } else {
                diagnostics.push(unsupported());
                None
            }
        }
        SourceExpr::Constant(Constant::String(value)) => Some(Expression::Str(value.clone())),
        SourceExpr::Name(value) => Some(Expression::Name(value.clone())),
        SourceExpr::Binary {
            left,
            operator,
            right,
        } => {
            let op = match operator.as_str() {
                "+" => BinaryOperator::Add,
                "-" => BinaryOperator::Subtract,
                "*" => BinaryOperator::Multiply,
                "/" => BinaryOperator::Divide,
                "//" => BinaryOperator::FloorDivide,
                "%" => BinaryOperator::Modulo,
                _ => {
                    diagnostics.push(unsupported());
                    return None;
                }
            };
            Some(Expression::Binary {
                op,
                left: Box::new(lower_expression(left, function, diagnostics)?),
                right: Box::new(lower_expression(right, function, diagnostics)?),
            })
        }
        SourceExpr::Unary { operator, operand } => {
            let op = match operator.as_str() {
                "+" => UnaryOperator::Positive,
                "-" => UnaryOperator::Negative,
                "not" => UnaryOperator::Not,
                _ => {
                    diagnostics.push(unsupported());
                    return None;
                }
            };
            Some(Expression::Unary {
                op,
                value: Box::new(lower_expression(operand, function, diagnostics)?),
            })
        }
        SourceExpr::Compare {
            left,
            operators,
            comparators,
        } if operators.len() == 1 && comparators.len() == 1 => {
            let op = match operators[0].as_str() {
                "==" => Comparison::Equal,
                "!=" => Comparison::NotEqual,
                "<" => Comparison::Less,
                "<=" => Comparison::LessEqual,
                ">" => Comparison::Greater,
                ">=" => Comparison::GreaterEqual,
                _ => {
                    diagnostics.push(unsupported());
                    return None;
                }
            };
            Some(Expression::Compare {
                op,
                left: Box::new(lower_expression(left, function, diagnostics)?),
                right: Box::new(lower_expression(&comparators[0], function, diagnostics)?),
            })
        }
        SourceExpr::Boolean { operator, values } => {
            let op = match operator.as_str() {
                "and" => BooleanOperator::And,
                "or" => BooleanOperator::Or,
                _ => {
                    diagnostics.push(unsupported());
                    return None;
                }
            };
            let values = values
                .iter()
                .map(|value| lower_expression(value, function, diagnostics))
                .collect::<Option<Vec<_>>>()?;
            Some(Expression::Boolean { op, values })
        }
        SourceExpr::Call {
            function: callee,
            arguments,
        } => {
            if let SourceExpr::Name(constructor) = callee.as_ref()
                && constructor == "deref"
                && arguments.len() == 1
                && let CallArgument::Positional(reference) = &arguments[0]
            {
                return Some(Expression::Dereference(Box::new(lower_expression(
                    reference,
                    function,
                    diagnostics,
                )?)));
            }
            if let SourceExpr::Name(constructor) = callee.as_ref()
                && matches!(constructor.as_str(), "borrow" | "borrow_mut")
                && arguments.len() == 1
                && let CallArgument::Positional(SourceExpr::Name(owner)) = &arguments[0]
            {
                return Some(Expression::Borrow {
                    name: owner.clone(),
                    mutable: constructor == "borrow_mut",
                });
            }
            let SourceExpr::Name(name) = callee.as_ref() else {
                diagnostics.push(unsupported());
                return None;
            };
            let arguments = arguments
                .iter()
                .map(|argument| {
                    if let CallArgument::Positional(value) = argument {
                        lower_expression(value, function, diagnostics)
                    } else {
                        diagnostics.push(Diagnostic::new(
                            function,
                            "HRT2102",
                            "starred and keyword arguments are not supported",
                        ));
                        None
                    }
                })
                .collect::<Option<Vec<_>>>()?;
            Some(Expression::Call {
                function: name.clone(),
                arguments,
            })
        }
        _ => {
            diagnostics.push(unsupported());
            None
        }
    }
}

#[cfg(test)]
mod source_lowering_tests {
    use super::{check_module, check_source, lower_source};

    #[test]
    fn checks_class_declarations_alongside_top_level_functions() {
        let source = "class Account:\n    balance: int\n    def amount(self) -> int:\n        return 10\n\ndef main() -> int:\n    return 1\n";
        assert!(check_source(source).is_ok());
        assert!(
            lower_source(source).is_err(),
            "raw HIR lowering still rejects unrepresented class nodes"
        );
    }

    #[test]
    fn checks_nominal_class_types_in_function_signatures_and_locals() {
        let source = "class Account:
    balance: int

def preserve(value: Account) -> Account:
    result: Account = value
    return result
";
        assert!(check_source(source).is_ok());
    }

    #[test]
    fn rejects_unknown_nominal_class_annotations() {
        let source = "def preserve(value: Missing) -> Missing:
    return value
";
        let errors = check_source(source).expect_err("unknown nominal type must be rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2102"));
    }

    #[test]
    fn accepts_borrowed_function_parameter_and_call_with_reference_local() {
        let source = "def inspect(value: Borrow[int]) -> int:\n    return deref(value)\n\ndef main() -> int:\n    owner: int = 9\n    view: Borrow[int] = borrow(owner)\n    return inspect(view)\n";
        assert!(check_source(source).is_ok());
    }

    #[test]
    fn accepts_shared_reborrow_from_mutable_reference() {
        let source = "def main() -> int:\n    owner: int = 7\n    parent: MutableBorrow[int] = borrow_mut(owner)\n    child: Borrow[int] = borrow(parent)\n    return deref(child)\n";
        assert!(check_source(source).is_ok());
    }

    #[test]
    fn checks_dereference_of_a_borrowed_local() {
        let source = "def main() -> int:\n    owner: int = 42\n    view: Borrow[int] = borrow(owner)\n    return deref(view)\n";
        assert!(check_source(source).is_ok());
    }

    #[test]
    fn lowers_and_checks_python_syntax_source() {
        let source = "def add(a: int, b: int) -> int:\n    return a + b\n\ndef main() -> None:\n    result: int = add(20, 22)\n    print(str(result))\n";
        let module = lower_source(source).expect("source lowering");
        assert_eq!(module.functions.len(), 2);
        assert!(check_module(&module).is_ok());
    }

    #[test]
    fn rejects_use_after_move_in_python_syntax_source() {
        let source = "def consume(value: str) -> str:\n    owned: str = value\n    return value\n";
        let errors = super::check_source(source).expect_err("the first assignment moves value");
        assert!(errors.iter().any(|error| error.code == "HRT2201"));
    }

    #[test]
    fn reports_unsupported_syntax_semantics_instead_of_dropping_them() {
        let source = "def main() -> None:\n    for value in [1, 2]:\n        print(value)\n";
        let errors = lower_source(source).expect_err("unsupported for loop");
        assert!(
            errors
                .iter()
                .any(|error| error.message.contains("not supported"))
        );
    }
}

#[cfg(test)]
mod structured_diagnostic_tests {
    use super::lower_source;
    use hertz_types::Type;

    #[test]
    fn semantic_lowering_diagnostics_include_function_source_spans() {
        let source = "def main() -> None:\n    for value in [1, 2]:\n        print(value)\n";
        let errors = lower_source(source).expect_err("unsupported loop");
        let diagnostic = errors
            .iter()
            .find(|item| item.code == "HRT2102")
            .expect("unsupported diagnostic");
        let span = diagnostic.span.expect("function source span");
        assert_eq!(span.line, 1);
        assert_eq!(span.column, 1);
        assert!(span.end_byte > span.start_byte);
    }

    #[test]
    fn requires_explicit_borrow_expression_for_borrow_annotations() {
        let valid = "def inspect(data: list[int]) -> None:\n    view: Borrow[list[int]] = borrow(data)\n    pass\n";
        assert!(super::check_source(valid).is_ok());
        let implicit =
            "def inspect(data: list[int]) -> None:\n    view: Borrow[list[int]] = data\n    pass\n";
        let errors =
            super::check_source(implicit).expect_err("implicit reference conversion must fail");
        assert!(
            errors
                .iter()
                .any(|item| item.message.contains("explicit borrow expression"))
        );
    }

    #[test]
    fn rejects_shared_mutable_borrow_annotation_mismatch() {
        let source = "def inspect(data: list[int]) -> None:\n    view: MutableBorrow[list[int]] = borrow(data)\n    pass\n";
        let errors = super::check_source(source)
            .expect_err("shared expression cannot initialize mutable borrow");
        assert!(
            errors
                .iter()
                .any(|item| item.message.contains("explicit borrow expression"))
        );
    }

    #[test]
    fn checks_explicit_borrow_expression_type_and_owner_existence() {
        let valid = "def inspect() -> None:\n    data: list[int] = [1, 2]\n    view: Borrow[list[int]] = borrow(data)\n    pass\n";
        // The current source subset does not yet lower collection literals.
        let unresolved =
            super::check_source(valid).expect_err("collection literal remains unsupported");
        assert!(
            !unresolved.is_empty(),
            "unsupported collection literal must be rejected"
        );

        let unknown = "def inspect() -> None:\n    view: Borrow[str] = borrow(missing)\n    pass\n";
        let errors = super::check_source(unknown).expect_err("unknown owner cannot be borrowed");
        assert!(
            errors
                .iter()
                .any(|item| item.message.contains("cannot borrow unknown owner"))
        );
    }

    #[test]
    fn rejects_borrowed_reference_return_without_escape_analysis() {
        let source = "def expose(data: list[int]) -> Borrow[list[int]]:\n    view: Borrow[list[int]] = borrow(data)\n    return view\n";
        let errors = super::check_source(source).expect_err("borrowed return is not supported");
        assert!(
            errors
                .iter()
                .any(|item| item.message.contains("returning borrowed references"))
        );
    }

    #[test]
    fn parses_python_style_shared_and_mutable_borrow_annotations() {
        let source = r"
def inspect(data: Borrow[list[int]]) -> None:
    pass

def update(data: MutableBorrow[list[int]]) -> None:
    pass
";
        let lowered =
            lower_source(source).expect("borrowed parameter types are represented in semantic IR");
        assert_eq!(lowered.functions.len(), 2);
        assert_eq!(
            lowered.functions[0].parameters[0].ty,
            Type::Borrow(Box::new(Type::List(Box::new(Type::Int))))
        );
        assert_eq!(
            lowered.functions[1].parameters[0].ty,
            Type::MutableBorrow(Box::new(Type::List(Box::new(Type::Int))))
        );
    }

    #[test]
    fn typed_semantic_diagnostics_include_function_source_spans() {
        let source = "def main() -> int:\n    answer: int = \"wrong\"\n    return answer\n";
        let errors = super::check_source(source).expect_err("type mismatch");
        let diagnostic = errors
            .iter()
            .find(|item| item.code == "HRT2003")
            .expect("type diagnostic");
        assert_eq!(diagnostic.span.expect("function span").line, 1);
    }

    #[test]
    fn parser_diagnostics_survive_semantic_frontend_boundary() {
        let errors = lower_source("def broken(:\n    pass\n").expect_err("invalid syntax");
        assert_eq!(errors[0].code, "HRT1001");
        assert!(errors[0].span.is_some());
        assert!(errors[0].span.expect("source span").line >= 1);
    }
}
