#![allow(clippy::result_large_err)]

//! Lower the checked semantic IR into typed, backend-independent MIR.
//!
//! The initial lowering slice handles straight-line functions, local slots,
//! scalar literals, unary/binary/comparison expressions and direct calls.
//! Structured control flow and short-circuit boolean expressions are rejected
//! explicitly until their CFG lowering is implemented.

use super::{
    BasicBlock, BlockId, Function, Instruction, LiteralValue, Local, LocalId, Module, Terminator,
};
use hertz_diagnostics::Diagnostic;
use hertz_semantic::{
    BooleanOperator, CheckedModule, Expression, Module as SemanticModule, Statement,
};
use hertz_types::Type;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
struct Value {
    id: u32,
    ty: Type,
}

struct FunctionLowerer<'a> {
    source: &'a hertz_semantic::Function,
    checked: &'a CheckedModule,
    locals: Vec<Local>,
    scopes: Vec<BTreeMap<String, LocalId>>,
    instructions: Vec<Instruction>,
    blocks: Vec<BasicBlock>,
    current_block: BlockId,
    next_block: u32,
    current_terminated: bool,
    next_value: u32,
}

impl<'a> FunctionLowerer<'a> {
    fn new(source: &'a hertz_semantic::Function, checked: &'a CheckedModule) -> Self {
        let mut lowerer = Self {
            source,
            checked,
            locals: Vec::new(),
            scopes: vec![BTreeMap::new()],
            instructions: Vec::new(),
            blocks: Vec::new(),
            current_block: BlockId(0),
            next_block: 1,
            current_terminated: false,
            next_value: 0,
        };
        for (index, parameter) in source.parameters.iter().enumerate() {
            let parameter_index =
                u32::try_from(index).expect("parameter count fits the MIR index space");
            let id = LocalId(parameter_index);
            lowerer.locals.push(Local {
                id,
                name: parameter.name.clone(),
                ty: parameter.ty.clone(),
                parameter_index: Some(parameter_index),
            });
            lowerer
                .scopes
                .last_mut()
                .expect("function scope exists")
                .insert(parameter.name.clone(), id);
        }
        lowerer
    }

    fn diagnostic(&self, code: &'static str, message: impl Into<String>) -> Diagnostic {
        Diagnostic::error(
            code,
            format!("function '{}': {}", self.source.name, message.into()),
        )
    }

    fn fresh_value(&mut self) -> Result<u32, Diagnostic> {
        let id = self.next_value;
        self.next_value = self
            .next_value
            .checked_add(1)
            .ok_or_else(|| self.diagnostic("HRT3101", "MIR value identifier space exhausted"))?;
        Ok(id)
    }

    fn allocate_local(&mut self, name: String, ty: Type) -> Result<LocalId, Diagnostic> {
        if self
            .scopes
            .last()
            .is_some_and(|scope| scope.contains_key(&name))
        {
            return Err(self.diagnostic(
                "HRT3102",
                format!("local '{name}' is declared more than once in this scope"),
            ));
        }
        let id = LocalId(
            u32::try_from(self.locals.len())
                .map_err(|_| self.diagnostic("HRT3103", "MIR local identifier space exhausted"))?,
        );
        self.locals.push(Local {
            id,
            name: name.clone(),
            ty,
            parameter_index: None,
        });
        self.scopes
            .last_mut()
            .expect("function scope exists")
            .insert(name, id);
        Ok(id)
    }

    fn lookup_local(&self, name: &str) -> Option<&Local> {
        let id = self.scopes.iter().rev().find_map(|scope| scope.get(name))?;
        self.locals.iter().find(|local| local.id == *id)
    }

    fn create_block(&mut self) -> Result<BlockId, Diagnostic> {
        let id = BlockId(self.next_block);
        self.next_block = self
            .next_block
            .checked_add(1)
            .ok_or_else(|| self.diagnostic("HRT3112", "MIR block identifier space exhausted"))?;
        Ok(id)
    }

    fn switch_to(&mut self, block: BlockId) {
        self.current_block = block;
        self.instructions.clear();
        self.current_terminated = false;
    }

    fn terminate_current(&mut self, terminator: Terminator) -> Result<(), Diagnostic> {
        if self.current_terminated {
            return Err(self.diagnostic("HRT3113", "basic block already has a terminator"));
        }
        self.blocks.push(BasicBlock {
            id: self.current_block,
            instructions: std::mem::take(&mut self.instructions),
            terminator,
        });
        self.current_terminated = true;
        Ok(())
    }

    fn allocate_internal_local(&mut self, ty: Type) -> Result<LocalId, Diagnostic> {
        let id = LocalId(
            u32::try_from(self.locals.len())
                .map_err(|_| self.diagnostic("HRT3103", "MIR local identifier space exhausted"))?,
        );
        self.locals.push(Local {
            id,
            name: format!("<temporary:{}>", id.0),
            ty,
            parameter_index: None,
        });
        Ok(id)
    }

    fn load_local(&mut self, local: &Local) -> Result<Value, Diagnostic> {
        let id = self.fresh_value()?;
        self.instructions.push(Instruction::LoadLocal {
            result: id,
            local: local.id,
            ty: local.ty.clone(),
        });
        Ok(Value {
            id,
            ty: local.ty.clone(),
        })
    }

    fn lower_boolean(
        &mut self,
        op: BooleanOperator,
        values: &[Expression],
    ) -> Result<Value, Diagnostic> {
        let Some(first) = values.first() else {
            return Err(self.diagnostic("HRT3106", "empty boolean expression cannot be lowered"));
        };
        let first = self.lower_expression(first)?;
        let temporary = self.allocate_internal_local(Type::Bool)?;
        self.instructions.push(Instruction::StoreLocal {
            local: temporary,
            value: first.id,
        });

        for expression in &values[1..] {
            let local = self.locals[temporary.0 as usize].clone();
            let condition = self.load_local(&local)?;
            let rhs_block = self.create_block()?;
            let merge_block = self.create_block()?;
            let (then_block, else_block) = match op {
                BooleanOperator::And => (rhs_block, merge_block),
                BooleanOperator::Or => (merge_block, rhs_block),
            };
            self.terminate_current(Terminator::Branch {
                condition: condition.id,
                then_block,
                else_block,
            })?;

            self.switch_to(rhs_block);
            let rhs = self.lower_expression(expression)?;
            self.instructions.push(Instruction::StoreLocal {
                local: temporary,
                value: rhs.id,
            });
            self.terminate_current(Terminator::Jump(merge_block))?;
            self.switch_to(merge_block);
        }

        let local = self.locals[temporary.0 as usize].clone();
        self.load_local(&local)
    }

    fn lower_if(
        &mut self,
        condition: &Expression,
        then_body: &[Statement],
        else_body: &[Statement],
    ) -> Result<(), Diagnostic> {
        let condition = self.lower_expression(condition)?;
        let then_block = self.create_block()?;
        let else_block = self.create_block()?;
        let merge_block = self.create_block()?;
        self.terminate_current(Terminator::Branch {
            condition: condition.id,
            then_block,
            else_block,
        })?;

        self.switch_to(then_block);
        self.scopes.push(BTreeMap::new());
        self.lower_block(then_body)?;
        self.scopes.pop();
        let then_terminated = self.current_terminated;
        if !then_terminated {
            self.terminate_current(Terminator::Jump(merge_block))?;
        }

        self.switch_to(else_block);
        self.scopes.push(BTreeMap::new());
        self.lower_block(else_body)?;
        self.scopes.pop();
        let else_terminated = self.current_terminated;
        if !else_terminated {
            self.terminate_current(Terminator::Jump(merge_block))?;
        }

        self.switch_to(merge_block);
        if then_terminated && else_terminated {
            self.terminate_current(Terminator::Unreachable)?;
        }
        Ok(())
    }

    fn lower_while(
        &mut self,
        condition: &Expression,
        body: &[Statement],
    ) -> Result<(), Diagnostic> {
        let header_block = self.create_block()?;
        let body_block = self.create_block()?;
        let exit_block = self.create_block()?;
        self.terminate_current(Terminator::Jump(header_block))?;

        self.switch_to(header_block);
        let condition = self.lower_expression(condition)?;
        self.terminate_current(Terminator::Branch {
            condition: condition.id,
            then_block: body_block,
            else_block: exit_block,
        })?;

        self.switch_to(body_block);
        self.scopes.push(BTreeMap::new());
        self.lower_block(body)?;
        self.scopes.pop();
        if !self.current_terminated {
            self.terminate_current(Terminator::Jump(header_block))?;
        }

        self.switch_to(exit_block);
        Ok(())
    }

    fn lower_block(&mut self, statements: &[Statement]) -> Result<(), Diagnostic> {
        for statement in statements {
            self.lower_statement(statement)?;
            if self.current_terminated {
                break;
            }
        }
        Ok(())
    }

    fn emit_literal(&mut self, value: LiteralValue, ty: Type) -> Result<Value, Diagnostic> {
        let id = self.fresh_value()?;
        self.instructions.push(Instruction::Literal {
            result: id,
            value,
            ty: ty.clone(),
        });
        Ok(Value { id, ty })
    }

    #[allow(clippy::too_many_lines)]
    fn lower_expression(&mut self, expression: &Expression) -> Result<Value, Diagnostic> {
        match expression {
            Expression::None => self.emit_literal(LiteralValue::None, Type::None),
            Expression::Bool(value) => self.emit_literal(LiteralValue::Bool(*value), Type::Bool),
            Expression::Int(value) => self.emit_literal(LiteralValue::Int(*value), Type::Int),
            Expression::Str(value) => {
                self.emit_literal(LiteralValue::Str(value.clone()), Type::Str)
            }
            Expression::Float(bits) => self.emit_literal(LiteralValue::Float(*bits), Type::Float),
            Expression::Name(name) => {
                let local = self.lookup_local(name).cloned().ok_or_else(|| {
                    self.diagnostic(
                        "HRT3105",
                        format!("unknown local '{name}' during MIR lowering"),
                    )
                })?;
                let id = self.fresh_value()?;
                self.instructions.push(Instruction::LoadLocal {
                    result: id,
                    local: local.id,
                    ty: local.ty.clone(),
                });
                Ok(Value { id, ty: local.ty })
            }
            Expression::Binary { op, left, right } => {
                let left = self.lower_expression(left)?;
                let right = self.lower_expression(right)?;
                let ty = match op {
                    hertz_semantic::BinaryOperator::Divide => Type::Float,
                    _ => left.ty.clone(),
                };
                let id = self.fresh_value()?;
                self.instructions.push(Instruction::Binary {
                    result: id,
                    op: *op,
                    ty: ty.clone(),
                    left: left.id,
                    right: right.id,
                });
                Ok(Value { id, ty })
            }
            Expression::Unary { op, value } => {
                let value = self.lower_expression(value)?;
                let ty = if *op == hertz_semantic::UnaryOperator::Not {
                    Type::Bool
                } else {
                    value.ty.clone()
                };
                let id = self.fresh_value()?;
                self.instructions.push(Instruction::Unary {
                    result: id,
                    op: *op,
                    ty: ty.clone(),
                    value: value.id,
                });
                Ok(Value { id, ty })
            }
            Expression::Compare { op, left, right } => {
                let left = self.lower_expression(left)?;
                let right = self.lower_expression(right)?;
                let id = self.fresh_value()?;
                self.instructions.push(Instruction::Compare {
                    result: id,
                    op: *op,
                    left: left.id,
                    right: right.id,
                });
                Ok(Value { id, ty: Type::Bool })
            }
            Expression::Boolean { op, values } => self.lower_boolean(*op, values),
            Expression::Call {
                function,
                arguments,
            } => {
                let arguments = arguments
                    .iter()
                    .map(|argument| self.lower_expression(argument))
                    .collect::<Result<Vec<_>, _>>()?;
                let returns = if let Some(signature) = self.checked.functions.get(function) {
                    signature.returns.clone()
                } else {
                    match function.as_str() {
                        "print" => Type::None,
                        "str" => Type::Str,
                        "int" => Type::Int,
                        "float" => Type::Float,
                        "bool" => Type::Bool,
                        _ => {
                            return Err(self.diagnostic(
                                "HRT3107",
                                format!("unknown function '{function}' during MIR lowering"),
                            ));
                        }
                    }
                };
                let result = if returns == Type::None {
                    None
                } else {
                    Some(self.fresh_value()?)
                };
                self.instructions.push(Instruction::Call {
                    result,
                    function: function.clone(),
                    arguments: arguments.iter().map(|argument| argument.id).collect(),
                    returns: returns.clone(),
                });
                if let Some(id) = result {
                    Ok(Value { id, ty: returns })
                } else {
                    self.emit_literal(LiteralValue::None, Type::None)
                }
            }
        }
    }

    fn lower_statement(&mut self, statement: &Statement) -> Result<(), Diagnostic> {
        if self.current_terminated {
            return Err(self.diagnostic("HRT3108", "statement appears after a terminating return"));
        }
        match statement {
            Statement::Let {
                name,
                annotation,
                value,
            } => {
                let value = self.lower_expression(value)?;
                let local = self.allocate_local(name.clone(), annotation.clone())?;
                self.instructions.push(Instruction::StoreLocal {
                    local,
                    value: value.id,
                });
            }
            Statement::Assign { name, value } => {
                let local = self.lookup_local(name).cloned().ok_or_else(|| {
                    self.diagnostic(
                        "HRT3109",
                        format!("assignment to unknown local '{name}' during MIR lowering"),
                    )
                })?;
                let value = self.lower_expression(value)?;
                self.instructions.push(Instruction::StoreLocal {
                    local: local.id,
                    value: value.id,
                });
            }
            Statement::Return(value) => {
                let value = value
                    .as_ref()
                    .map(|expression| self.lower_expression(expression))
                    .transpose()?;
                self.terminate_current(Terminator::Return(value.map(|value| value.id)))?;
            }
            Statement::Expression(expression) => {
                self.lower_expression(expression)?;
            }
            Statement::Pass => {}
            Statement::If {
                condition,
                then_body,
                else_body,
            } => {
                self.lower_if(condition, then_body, else_body)?;
            }
            Statement::While { condition, body } => {
                self.lower_while(condition, body)?;
            }
        }
        Ok(())
    }

    fn finish(mut self) -> Result<Function, Diagnostic> {
        self.lower_block(&self.source.body.clone())?;
        if !self.current_terminated {
            let terminator = if self.source.returns == Type::None {
                Terminator::Return(None)
            } else {
                Terminator::Unreachable
            };
            self.terminate_current(terminator)?;
        }
        let parameters = self
            .source
            .parameters
            .iter()
            .map(|parameter| parameter.ty.clone())
            .collect();
        Ok(Function {
            name: self.source.name.clone(),
            parameters,
            returns: self.source.returns.clone(),
            locals: self.locals,
            blocks: self.blocks,
            entry: BlockId(0),
        })
    }
}

/// Lower a successfully checked semantic module into the initial typed MIR subset.
///
/// This first lowering slice supports straight-line statements and expressions.
/// Structured control flow and short-circuit boolean expressions are rejected
/// with diagnostics rather than omitted from the generated MIR.
///
/// # Errors
/// Returns diagnostics when a function or expression is outside the current
/// MIR lowering subset or when the checked signatures do not match the module.
pub fn lower_module(
    module: &SemanticModule,
    checked: &CheckedModule,
) -> Result<Module, Vec<Diagnostic>> {
    let mut functions = Vec::with_capacity(module.functions.len());
    let mut diagnostics = Vec::new();
    for function in &module.functions {
        if !checked.functions.contains_key(&function.name) {
            diagnostics.push(Diagnostic::error(
                "HRT3111",
                format!(
                    "function '{}' is missing from checked semantic signatures",
                    function.name
                ),
            ));
            continue;
        }
        match FunctionLowerer::new(function, checked).finish() {
            Ok(lowered) => functions.push(lowered),
            Err(error) => diagnostics.push(error),
        }
    }
    if diagnostics.is_empty() {
        Ok(Module { functions })
    } else {
        Err(diagnostics)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verify_module;
    use hertz_semantic::{check_module, lower_source};

    fn lower(source: &str) -> Result<Module, Vec<Diagnostic>> {
        let semantic = lower_source(source).map_err(|items| {
            items
                .into_iter()
                .map(|item| item.into_shared(Some(source)))
                .collect::<Vec<_>>()
        })?;
        let checked = check_module(&semantic).map_err(|items| {
            items
                .into_iter()
                .map(|item| item.into_shared(None))
                .collect::<Vec<_>>()
        })?;
        lower_module(&semantic, &checked)
    }

    #[test]
    fn lowers_typed_locals_arithmetic_and_return() {
        let mir = lower(
            "def add(left: int, right: int) -> int:\n    result: int = left + right\n    return result\n",
        )
        .expect("typed function should lower");
        assert_eq!(mir.functions.len(), 1);
        assert_eq!(mir.functions[0].locals.len(), 3);
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_direct_function_calls() {
        let mir = lower(
            "def add(left: int, right: int) -> int:\n    return left + right\n\ndef main() -> int:\n    result: int = add(20, 22)\n    return result\n",
        )
        .expect("direct calls should lower");
        assert_eq!(mir.functions.len(), 2);
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_if_else_control_flow() {
        let mir = lower(
            "def choose(flag: bool) -> int:\n    result: int = 1\n    if flag:\n        result = 2\n    else:\n        result = 3\n    return result\n",
        )
        .expect("if/else should lower to blocks");
        assert!(mir.functions[0].blocks.len() >= 4);
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_while_loop_control_flow() {
        let mir = lower(
            "def sum_to(limit: int) -> int:\n    total: int = 0\n    while limit > 0:\n        total = total + limit\n        limit = limit - 1\n    return total\n",
        )
        .expect("while loop should lower to a back-edge");
        assert!(mir.functions[0].blocks.len() >= 4);
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_float_literal_payload_without_claiming_native_codegen() {
        let mir = lower("def value() -> float:\n    return 1.25\n")
            .expect("float literal payload should be represented in MIR");
        let instructions = &mir.functions[0].blocks[0].instructions;
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            Instruction::Literal {
                value: LiteralValue::Float(bits),
                ty: Type::Float,
                ..
            } if *bits == 1.25_f64.to_bits()
        )));
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_short_circuit_boolean_control_flow() {
        let mir =
            lower("def choose(left: bool, right: bool) -> bool:\n    return left and right\n")
                .expect("short-circuit and should lower to branches");
        assert!(mir.functions[0].blocks.len() >= 3);
        assert!(verify_module(&mir).is_ok());
    }
}
