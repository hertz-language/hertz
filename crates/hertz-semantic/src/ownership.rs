//! Conservative ownership analysis for the initial typed Hertz IR.
//!
//! Hertz bindings own non-Copy values. Reading a non-Copy name in a value
//! position moves it. Comparisons and selected built-ins borrow their inputs.
//! This pass mirrors lexical scopes and control-flow joins from type checking.

use crate::{Diagnostic, Expression, Function, Module, Statement};
use hertz_types::Type;
use std::collections::BTreeMap;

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

#[derive(Clone, Debug, Default)]
struct Environment {
    scopes: Vec<BTreeMap<String, Binding>>,
}

impl Environment {
    fn new() -> Self {
        Self {
            scopes: vec![BTreeMap::new()],
        }
    }
    fn push_scope(&mut self) {
        self.scopes.push(BTreeMap::new());
    }
    fn pop_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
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
        Type::None | Type::Bool | Type::Int | Type::Float | Type::Function { .. } | Type::Error => {
            true
        }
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
        let Some(binding) = env.get_mut(name) else {
            return Type::Error;
        };
        if binding.state == State::Moved {
            self.error("HRT2201", format!("use of moved value '{name}'; the value was moved and has not been reinitialized"));
            return binding.ty.clone();
        }
        if consume && !is_copy(&binding.ty) {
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
            Expression::None
            | Expression::Bool(_)
            | Expression::Int(_)
            | Expression::Float(_)
            | Expression::Str(_) => {}
        }
    }

    fn block(&mut self, body: &[Statement], env: &mut Environment) -> bool {
        let mut returns = false;
        for statement in body {
            if returns {
                break;
            }
            returns = self.statement(statement, env);
        }
        returns
    }

    fn statement(&mut self, statement: &Statement, env: &mut Environment) -> bool {
        match statement {
            Statement::Let {
                name,
                annotation,
                value,
            } => {
                self.expression(value, env, true);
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
                self.expression(value, env, true);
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
