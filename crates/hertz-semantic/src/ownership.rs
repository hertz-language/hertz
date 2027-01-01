//! Conservative ownership analysis for the initial typed Hertz IR.
//!
//! Hertz bindings own non-Copy values. Reading a non-Copy name in a value
//! position moves it. Comparisons and selected built-ins borrow their inputs.
//! This pass mirrors lexical scopes and control-flow joins from type checking.

use crate::{Diagnostic, Expression, Function, Module, Statement};
use hertz_types::Type;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Available,
    Moved,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Binding {
    ty: Type,
    state: State,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum LoanKind {
    Shared,
    Mutable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Loan {
    owner: String,
    reference: String,
    kind: LoanKind,
}

#[derive(Clone, Debug, Default)]
struct Environment {
    scopes: Vec<BTreeMap<String, Binding>>,
    loans: Vec<Loan>,
}

impl Environment {
    fn new() -> Self {
        Self {
            scopes: vec![BTreeMap::new()],
            loans: Vec::new(),
        }
    }
    fn push_scope(&mut self) {
        self.scopes.push(BTreeMap::new());
    }
    fn pop_scope(&mut self) {
        if self.scopes.len() > 1
            && let Some(scope) = self.scopes.pop()
        {
            self.loans
                .retain(|loan| !scope.contains_key(&loan.reference));
        }
    }
    fn insert(&mut self, name: String, binding: Binding) {
        self.scopes
            .last_mut()
            .expect("function scope exists")
            .insert(name, binding);
    }
    fn get_mut(&mut self, name: &str) -> Option<&mut Binding> {
        self.scopes
            .iter_mut()
            .rev()
            .find_map(|scope| scope.get_mut(name))
    }
    fn join_existing_states(
        &mut self,
        left: &Self,
        right: &Self,
        left_returns: bool,
        right_returns: bool,
    ) {
        self.loans = match (left_returns, right_returns) {
            (true, false) => right.loans.clone(),
            (false, true) => left.loans.clone(),
            _ => left.loans.iter().chain(&right.loans).cloned().collect(),
        };
        self.loans.sort_by(|a, b| {
            (&a.owner, &a.reference, a.kind).cmp(&(&b.owner, &b.reference, b.kind))
        });
        self.loans.dedup();
        for (scope_index, scope) in self.scopes.iter_mut().enumerate() {
            for (name, binding) in scope {
                let left_state = left
                    .scopes
                    .get(scope_index)
                    .and_then(|s| s.get(name))
                    .map_or(State::Moved, |b| b.state);
                let right_state = right
                    .scopes
                    .get(scope_index)
                    .and_then(|s| s.get(name))
                    .map_or(State::Moved, |b| b.state);
                binding.state = match (left_returns, right_returns) {
                    (true, false) => right_state,
                    (false, true) => left_state,
                    _ if left_state == State::Available && right_state == State::Available => {
                        State::Available
                    }
                    _ => State::Moved,
                };
            }
        }
    }
}

fn is_copy(ty: &Type) -> bool {
    match ty {
        Type::None
        | Type::Bool
        | Type::Int
        | Type::Float
        | Type::Function { .. }
        | Type::Error
        | Type::Borrow(_)
        | Type::MutableBorrow(_) => true,
        Type::Tuple(items) | Type::Union(items) => items.iter().all(is_copy),
        Type::Optional(inner) => is_copy(inner),
        Type::Str
        | Type::Bytes
        | Type::List(_)
        | Type::Set(_)
        | Type::Dict(_, _)
        | Type::Named(_)
        | Type::Object
        | Type::Any => false,
    }
}

fn collect_expression_names(expression: &Expression, names: &mut BTreeSet<String>) {
    match expression {
        Expression::Name(name) | Expression::Borrow { name, .. } => {
            names.insert(name.clone());
        }
        Expression::Dereference(value) | Expression::Unary { value, .. } => {
            collect_expression_names(value, names);
        }
        Expression::Binary { left, right, .. } | Expression::Compare { left, right, .. } => {
            collect_expression_names(left, names);
            collect_expression_names(right, names);
        }
        Expression::Boolean { values, .. } => {
            for value in values {
                collect_expression_names(value, names);
            }
        }
        Expression::Call { arguments, .. } => {
            for value in arguments {
                collect_expression_names(value, names);
            }
        }
        Expression::None
        | Expression::Bool(_)
        | Expression::Int(_)
        | Expression::Float(_)
        | Expression::Str(_) => {}
    }
}

fn collect_statement_names(statement: &Statement, names: &mut BTreeSet<String>) {
    match statement {
        Statement::Let { value, .. } | Statement::Expression(value) => {
            collect_expression_names(value, names);
        }
        Statement::Assign { name, value } => {
            names.insert(name.clone());
            collect_expression_names(value, names);
        }
        Statement::Return(value) => {
            if let Some(value) = value {
                collect_expression_names(value, names);
            }
        }
        Statement::If {
            condition,
            then_body,
            else_body,
        } => {
            collect_expression_names(condition, names);
            for statement in then_body.iter().chain(else_body) {
                collect_statement_names(statement, names);
            }
        }
        Statement::While { condition, body } => {
            collect_expression_names(condition, names);
            for statement in body {
                collect_statement_names(statement, names);
            }
        }
        Statement::Pass => {}
    }
}

struct Checker<'a> {
    function: &'a str,
    diagnostics: Vec<Diagnostic>,
}

impl Checker<'_> {
    fn error(&mut self, code: &'static str, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic {
            function: self.function.to_owned(),
            message: message.into(),
            code,
            span: None,
        });
    }

    fn read_name(&mut self, name: &str, env: &mut Environment, consume: bool) -> Type {
        let is_copy_type = env
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .is_some_and(|binding| binding.ty.is_copy());
        let shared = env
            .loans
            .iter()
            .any(|loan| loan.owner == name && loan.kind == LoanKind::Shared);
        let mutable = env
            .loans
            .iter()
            .any(|loan| loan.owner == name && loan.kind == LoanKind::Mutable);
        if consume && !is_copy_type && shared {
            self.error(
                "HRT2212",
                format!("cannot move owner '{name}' while an active shared reference loan exists"),
            );
        }
        if mutable {
            self.error("HRT2213", format!("cannot access owner '{name}' directly while an active mutable reference loan exists"));
        }
        let Some(binding) = env.get_mut(name) else {
            return Type::Error;
        };
        if binding.state == State::Moved {
            self.error("HRT2201", format!("use of moved value '{name}'; the value was moved and has not been reinitialized"));
            return binding.ty.clone();
        }
        if consume && !is_copy(&binding.ty) && !shared && !mutable {
            binding.state = State::Moved;
        }
        binding.ty.clone()
    }

    fn expression(&mut self, expression: &Expression, env: &mut Environment, consume: bool) {
        match expression {
            Expression::Name(name) => {
                self.read_name(name, env, consume);
            }
            Expression::Binary { left, right, .. } => {
                self.expression(left, env, true);
                self.expression(right, env, true);
            }
            Expression::Unary { value, .. } => self.expression(value, env, true),
            Expression::Compare { left, right, .. } => {
                self.expression(left, env, false);
                self.expression(right, env, false);
            }
            Expression::Boolean { values, .. } => {
                for value in values {
                    self.expression(value, env, true);
                }
            }
            Expression::Call {
                function,
                arguments,
            } => {
                let borrows_arguments = matches!(
                    function.as_str(),
                    "print" | "str" | "int" | "float" | "bool"
                );
                for argument in arguments {
                    self.expression(argument, env, !borrows_arguments);
                }
            }
            Expression::Borrow { name, .. } => {
                self.read_name(name, env, false);
            }
            Expression::Dereference(reference) => self.expression(reference, env, false),
            Expression::None
            | Expression::Bool(_)
            | Expression::Int(_)
            | Expression::Float(_)
            | Expression::Str(_) => {}
        }
    }

    fn create_loan(&mut self, reference: &str, owner: &str, mutable: bool, env: &mut Environment) {
        let kind = if mutable {
            LoanKind::Mutable
        } else {
            LoanKind::Shared
        };
        let conflict = env
            .loans
            .iter()
            .any(|loan| loan.owner == owner && (mutable || loan.kind == LoanKind::Mutable));
        if conflict {
            self.error("HRT2210", format!("cannot create {kind:?} reference '{reference}' to '{owner}' while an incompatible reference loan exists"));
            return;
        }
        env.loans.retain(|loan| loan.reference != reference);
        env.loans.push(Loan {
            owner: owner.to_owned(),
            reference: reference.to_owned(),
            kind,
        });
    }

    fn release_reference(reference: &str, env: &mut Environment) {
        env.loans.retain(|loan| loan.reference != reference);
    }

    fn transfer_reference(value: &Expression, destination: &str, env: &mut Environment) {
        let Expression::Name(source) = value else {
            return;
        };
        if let Some(mut loan) = env
            .loans
            .iter()
            .find(|loan| loan.reference == *source)
            .cloned()
        {
            if loan.kind == LoanKind::Mutable {
                env.loans.retain(|candidate| candidate.reference != *source);
                destination.clone_into(&mut loan.reference);
                env.loans.push(loan);
                if let Some(binding) = env.get_mut(source) {
                    binding.state = State::Moved;
                }
            } else {
                destination.clone_into(&mut loan.reference);
                env.loans.push(loan);
            }
        }
    }

    fn block(&mut self, body: &[Statement], env: &mut Environment) -> bool {
        let mut returns = false;
        for (index, statement) in body.iter().enumerate() {
            if returns {
                break;
            }
            returns = self.statement(statement, env);
            let mut future = BTreeSet::new();
            for statement in &body[index + 1..] {
                collect_statement_names(statement, &mut future);
            }
            env.loans.retain(|loan| future.contains(&loan.reference));
        }
        returns
    }

    #[allow(clippy::too_many_lines)]
    fn statement(&mut self, statement: &Statement, env: &mut Environment) -> bool {
        match statement {
            Statement::Let {
                name,
                annotation,
                value,
            } => {
                if let Expression::Borrow {
                    name: owner,
                    mutable,
                } = value
                {
                    self.read_name(owner, env, false);
                    self.create_loan(name, owner, *mutable, env);
                } else {
                    self.expression(value, env, true);
                    Self::transfer_reference(value, name, env);
                }
                env.insert(
                    name.clone(),
                    Binding {
                        ty: annotation.clone(),
                        state: State::Available,
                    },
                );
                false
            }
            Statement::Assign { name, value } => {
                if env.loans.iter().any(|loan| loan.owner == *name) {
                    self.error(
                        "HRT2211",
                        format!(
                            "cannot assign to owner '{name}' while an active reference loan exists"
                        ),
                    );
                }
                if let Expression::Borrow {
                    name: owner,
                    mutable,
                } = value
                {
                    self.read_name(owner, env, false);
                    Self::release_reference(name, env);
                    self.create_loan(name, owner, *mutable, env);
                } else {
                    self.expression(value, env, true);
                    Self::release_reference(name, env);
                    Self::transfer_reference(value, name, env);
                }
                if let Some(binding) = env.get_mut(name) {
                    binding.state = State::Available;
                }
                false
            }
            Statement::Return(value) => {
                if let Some(value) = value {
                    self.expression(value, env, true);
                }
                true
            }
            Statement::Expression(value) => {
                self.expression(value, env, true);
                false
            }
            Statement::If {
                condition,
                then_body,
                else_body,
            } => {
                self.expression(condition, env, false);
                let before = env.clone();
                let mut then_env = before.clone();
                then_env.push_scope();
                let then_returns = self.block(then_body, &mut then_env);
                then_env.pop_scope();
                let mut else_env = before.clone();
                else_env.push_scope();
                let else_returns = self.block(else_body, &mut else_env);
                else_env.pop_scope();
                env.join_existing_states(&then_env, &else_env, then_returns, else_returns);
                then_returns && else_returns
            }
            Statement::While { condition, body } => {
                self.expression(condition, env, false);
                let mut loop_env = env.clone();
                loop_env.push_scope();
                self.block(body, &mut loop_env);
                loop_env.pop_scope();
                for (scope_index, scope) in env.scopes.iter_mut().enumerate() {
                    for (name, binding) in scope {
                        if loop_env
                            .scopes
                            .get(scope_index)
                            .and_then(|s| s.get(name))
                            .is_some_and(|after| after.state == State::Moved)
                        {
                            binding.state = State::Moved;
                        }
                    }
                }
                false
            }
            Statement::Pass => false,
        }
    }
}

pub(crate) fn check_module(module: &Module) -> Vec<Diagnostic> {
    module.functions.iter().flat_map(check_function).collect()
}

fn check_function(function: &Function) -> Vec<Diagnostic> {
    let mut env = Environment::new();
    for parameter in &function.parameters {
        env.insert(
            parameter.name.clone(),
            Binding {
                ty: parameter.ty.clone(),
                state: State::Available,
            },
        );
    }
    let mut checker = Checker {
        function: &function.name,
        diagnostics: Vec::new(),
    };
    checker.block(&function.body, &mut env);
    checker.diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Parameter, Type};

    fn list_parameter(name: &str) -> Parameter {
        Parameter {
            name: name.into(),
            ty: Type::List(Box::new(Type::Int)),
        }
    }

    #[test]
    fn moving_a_list_invalidates_its_previous_binding() {
        let module = Module {
            functions: vec![Function {
                name: "move_then_use".into(),
                parameters: vec![list_parameter("items")],
                returns: Type::List(Box::new(Type::Int)),
                body: vec![
                    Statement::Let {
                        name: "owned".into(),
                        annotation: Type::List(Box::new(Type::Int)),
                        value: Expression::Name("items".into()),
                    },
                    Statement::Return(Some(Expression::Name("items".into()))),
                ],
            }],
        };
        let diagnostics = check_module(&module);
        assert!(diagnostics.iter().any(|d| d.code == "HRT2201"));
    }

    #[test]
    fn scalar_values_are_copy_and_can_be_reused() {
        let module = Module {
            functions: vec![Function {
                name: "scalar".into(),
                parameters: vec![Parameter {
                    name: "n".into(),
                    ty: Type::Int,
                }],
                returns: Type::Int,
                body: vec![
                    Statement::Let {
                        name: "copy".into(),
                        annotation: Type::Int,
                        value: Expression::Name("n".into()),
                    },
                    Statement::Return(Some(Expression::Name("n".into()))),
                ],
            }],
        };
        assert_eq!(check_module(&module), Vec::<Diagnostic>::new());
    }

    #[test]
    fn reassignment_reinitializes_a_moved_binding() {
        let list = Type::List(Box::new(Type::Int));
        let module = Module {
            functions: vec![Function {
                name: "reinitialize".into(),
                parameters: vec![Parameter {
                    name: "items".into(),
                    ty: list.clone(),
                }],
                returns: list.clone(),
                body: vec![
                    Statement::Let {
                        name: "owned".into(),
                        annotation: list.clone(),
                        value: Expression::Name("items".into()),
                    },
                    Statement::Assign {
                        name: "items".into(),
                        value: Expression::Call {
                            function: "make".into(),
                            arguments: vec![],
                        },
                    },
                    Statement::Return(Some(Expression::Name("items".into()))),
                ],
            }],
        };
        // Ownership checking is independent from name/type validation; the
        // call is only a value producer in this focused pass.
        assert_eq!(check_module(&module), Vec::<Diagnostic>::new());
    }

    #[test]
    fn branch_join_rejects_a_value_moved_on_one_continuing_path() {
        let list = Type::List(Box::new(Type::Int));
        let module = Module {
            functions: vec![Function {
                name: "branch_move".into(),
                parameters: vec![
                    Parameter {
                        name: "items".into(),
                        ty: list.clone(),
                    },
                    Parameter {
                        name: "condition".into(),
                        ty: Type::Bool,
                    },
                ],
                returns: list,
                body: vec![
                    Statement::If {
                        condition: Expression::Name("condition".into()),
                        then_body: vec![Statement::Let {
                            name: "owned".into(),
                            annotation: Type::List(Box::new(Type::Int)),
                            value: Expression::Name("items".into()),
                        }],
                        else_body: vec![Statement::Pass],
                    },
                    Statement::Return(Some(Expression::Name("items".into()))),
                ],
            }],
        };
        assert!(check_module(&module).iter().any(|d| d.code == "HRT2201"));
    }

    #[test]
    fn loop_move_is_conservatively_visible_after_loop() {
        let list = Type::List(Box::new(Type::Int));
        let module = Module {
            functions: vec![Function {
                name: "loop_move".into(),
                parameters: vec![Parameter {
                    name: "items".into(),
                    ty: list.clone(),
                }],
                returns: list,
                body: vec![
                    Statement::While {
                        condition: Expression::Bool(true),
                        body: vec![Statement::Let {
                            name: "owned".into(),
                            annotation: Type::List(Box::new(Type::Int)),
                            value: Expression::Name("items".into()),
                        }],
                    },
                    Statement::Return(Some(Expression::Name("items".into()))),
                ],
            }],
        };
        assert!(check_module(&module).iter().any(|d| d.code == "HRT2201"));
    }

    #[test]
    fn branch_local_shadow_does_not_change_outer_ownership() {
        let list = Type::List(Box::new(Type::Int));
        let module = Module {
            functions: vec![Function {
                name: "shadow".into(),
                parameters: vec![
                    Parameter {
                        name: "items".into(),
                        ty: list.clone(),
                    },
                    Parameter {
                        name: "condition".into(),
                        ty: Type::Bool,
                    },
                ],
                returns: list.clone(),
                body: vec![
                    Statement::If {
                        condition: Expression::Name("condition".into()),
                        then_body: vec![
                            Statement::Let {
                                name: "items".into(),
                                annotation: list.clone(),
                                value: Expression::Call {
                                    function: "make".into(),
                                    arguments: vec![],
                                },
                            },
                            Statement::Expression(Expression::Name("items".into())),
                        ],
                        else_body: vec![Statement::Pass],
                    },
                    Statement::Return(Some(Expression::Name("items".into()))),
                ],
            }],
        };
        assert!(!check_module(&module).iter().any(|d| d.code == "HRT2201"));
    }

    #[test]
    fn nested_scope_move_of_shadow_does_not_move_outer_binding() {
        let list = Type::List(Box::new(Type::Int));
        let module = Module {
            functions: vec![Function {
                name: "nested_shadow".into(),
                parameters: vec![
                    Parameter {
                        name: "items".into(),
                        ty: list.clone(),
                    },
                    Parameter {
                        name: "outer".into(),
                        ty: Type::Bool,
                    },
                ],
                returns: list.clone(),
                body: vec![
                    Statement::If {
                        condition: Expression::Name("outer".into()),
                        then_body: vec![Statement::If {
                            condition: Expression::Bool(true),
                            then_body: vec![
                                Statement::Let {
                                    name: "items".into(),
                                    annotation: list.clone(),
                                    value: Expression::Call {
                                        function: "make".into(),
                                        arguments: vec![],
                                    },
                                },
                                Statement::Expression(Expression::Name("items".into())),
                            ],
                            else_body: vec![Statement::Pass],
                        }],
                        else_body: vec![Statement::Pass],
                    },
                    Statement::Return(Some(Expression::Name("items".into()))),
                ],
            }],
        };
        assert!(!check_module(&module).iter().any(|d| d.code == "HRT2201"));
    }

    #[test]
    fn builtin_conversion_borrows_non_copy_value() {
        let module = Module {
            functions: vec![Function {
                name: "convert".into(),
                parameters: vec![Parameter {
                    name: "value".into(),
                    ty: Type::Str,
                }],
                returns: Type::Str,
                body: vec![
                    Statement::Expression(Expression::Call {
                        function: "str".into(),
                        arguments: vec![Expression::Name("value".into())],
                    }),
                    Statement::Return(Some(Expression::Name("value".into()))),
                ],
            }],
        };
        assert_eq!(check_module(&module), Vec::<Diagnostic>::new());
    }

    #[test]
    fn comparisons_borrow_non_copy_values() {
        let module = Module {
            functions: vec![Function {
                name: "compare".into(),
                parameters: vec![
                    Parameter {
                        name: "left".into(),
                        ty: Type::Str,
                    },
                    Parameter {
                        name: "right".into(),
                        ty: Type::Str,
                    },
                ],
                returns: Type::Str,
                body: vec![
                    Statement::Expression(Expression::Compare {
                        op: crate::Comparison::Equal,
                        left: Box::new(Expression::Name("left".into())),
                        right: Box::new(Expression::Name("right".into())),
                    }),
                    Statement::Return(Some(Expression::Name("left".into()))),
                ],
            }],
        };
        assert_eq!(check_module(&module), Vec::<Diagnostic>::new());
    }
}
