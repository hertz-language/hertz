#![allow(clippy::result_large_err)]

//! Lower the checked semantic IR into typed, backend-independent MIR.
//!
//! The initial lowering slice handles straight-line functions, local slots,
//! scalar literals, unary/binary/comparison expressions and direct calls.
//! Structured control flow and short-circuit boolean expressions are rejected
//! explicitly until their CFG lowering is implemented.

use super::{
    BasicBlock, BlockId, BorrowId, BorrowKind, BorrowRecord, BorrowRegion, Function, Instruction,
    LiteralValue, Local, LocalAccess, LocalId, Module, Place, ReferenceBinding, Terminator,
};
use hertz_diagnostics::Diagnostic;
use hertz_semantic::{
    BooleanOperator, CheckedModule, Expression, Module as SemanticModule, Statement,
};
use hertz_types::Type;
use std::collections::{BTreeMap, BTreeSet};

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
    next_borrow: u32,
    borrows: Vec<BorrowRecord>,
    reference_bindings: Vec<ReferenceBinding>,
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
            next_borrow: 0,
            borrows: Vec::new(),
            reference_bindings: Vec::new(),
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
            let kind = match &parameter.ty {
                Type::Borrow(_) => Some(BorrowKind::Shared),
                Type::MutableBorrow(_) => Some(BorrowKind::Mutable),
                _ => None,
            };
            if let Some(kind) = kind {
                let borrow = BorrowId(lowerer.next_borrow);
                lowerer.next_borrow += 1;
                let region = BorrowRegion {
                    start: BlockId(0),
                    end: BlockId(0),
                };
                let place = Place {
                    local: id,
                    projections: vec![super::Projection::Dereference],
                };
                let result = lowerer.next_value;
                lowerer.next_value += 1;
                lowerer.borrows.push(BorrowRecord {
                    id: borrow,
                    place: place.clone(),
                    kind,
                    region,
                    parent: None,
                });
                lowerer.reference_bindings.push(ReferenceBinding {
                    local: id,
                    borrow,
                    kind,
                });
                lowerer.instructions.push(Instruction::BorrowLocal {
                    result,
                    borrow,
                    place,
                    kind,
                    region,
                    parent: None,
                });
                lowerer.instructions.push(Instruction::StoreLocal {
                    local: id,
                    value: result,
                });
            }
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
            access: if local.ty.is_copy() {
                LocalAccess::Copy
            } else {
                LocalAccess::Move
            },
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

    fn lower_expression(&mut self, expression: &Expression) -> Result<Value, Diagnostic> {
        self.lower_expression_with_borrow(expression, false)
    }

    #[allow(clippy::too_many_lines)]
    fn lower_expression_with_borrow(
        &mut self,
        expression: &Expression,
        borrow_non_copy: bool,
    ) -> Result<Value, Diagnostic> {
        match expression {
            Expression::Dereference(reference) => {
                let Expression::Name(name) = reference.as_ref() else {
                    return Err(self.diagnostic(
                        "HRT3121",
                        "deref currently requires a named reference local",
                    ));
                };
                let local = self.lookup_local(name).cloned().ok_or_else(|| {
                    self.diagnostic(
                        "HRT3105",
                        format!("unknown reference local '{name}' during dereference lowering"),
                    )
                })?;
                let binding = self
                    .reference_bindings
                    .iter()
                    .rev()
                    .find(|binding| binding.local == local.id)
                    .cloned()
                    .ok_or_else(|| {
                        self.diagnostic(
                            "HRT3120",
                            format!("reference local '{name}' has no known loan provenance"),
                        )
                    })?;
                let ty = match &local.ty {
                    Type::Borrow(inner) | Type::MutableBorrow(inner) => inner.as_ref().clone(),
                    other => {
                        return Err(self.diagnostic(
                            "HRT3122",
                            format!("deref expects a reference local, got {other}"),
                        ));
                    }
                };
                let id = self.fresh_value()?;
                self.instructions.push(Instruction::DereferenceReference {
                    result: id,
                    local: local.id,
                    borrow: binding.borrow,
                    kind: binding.kind,
                    ty: ty.clone(),
                });
                Ok(Value { id, ty })
            }
            Expression::Borrow { name, mutable } => {
                let owner = self.lookup_local(name).cloned().ok_or_else(|| {
                    self.diagnostic(
                        "HRT3115",
                        format!("cannot resolve borrow owner '{name}' to a local place"),
                    )
                })?;
                let (referent_type, place, parent) = match &owner.ty {
                    Type::Borrow(_) if *mutable => {
                        return Err(self.diagnostic(
                            "HRT3123",
                            "cannot mutably reborrow through a shared reference",
                        ));
                    }
                    Type::Borrow(inner) | Type::MutableBorrow(inner) => {
                        let parent = self
                            .reference_bindings
                            .iter()
                            .rev()
                            .find(|binding| binding.local == owner.id)
                            .cloned()
                            .ok_or_else(|| {
                                self.diagnostic(
                                    "HRT3124",
                                    "reborrow source has no active loan provenance",
                                )
                            })?;
                        let record = self
                            .borrows
                            .iter()
                            .find(|record| record.id == parent.borrow)
                            .ok_or_else(|| {
                                self.diagnostic(
                                    "HRT3124",
                                    "reborrow source loan metadata is missing",
                                )
                            })?;
                        (
                            inner.as_ref().clone(),
                            record.place.clone(),
                            Some(parent.borrow),
                        )
                    }
                    _ => (owner.ty.clone(), Place::local(owner.id), None),
                };
                let kind = if *mutable {
                    BorrowKind::Mutable
                } else {
                    BorrowKind::Shared
                };
                let ty = if *mutable {
                    Type::MutableBorrow(Box::new(referent_type))
                } else {
                    Type::Borrow(Box::new(referent_type))
                };
                let borrow = BorrowId(self.next_borrow);
                self.next_borrow = self.next_borrow.checked_add(1).ok_or_else(|| {
                    self.diagnostic("HRT3117", "MIR borrow identifier space exhausted")
                })?;
                let region = BorrowRegion {
                    start: self.current_block,
                    end: self.current_block,
                };
                let result = self.fresh_value()?;
                self.borrows.push(BorrowRecord {
                    id: borrow,
                    place: place.clone(),
                    kind,
                    region,
                    parent,
                });
                self.instructions.push(Instruction::BorrowLocal {
                    result,
                    borrow,
                    place,
                    kind,
                    region,
                    parent,
                });
                Ok(Value { id: result, ty })
            }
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
                if matches!(local.ty, Type::Borrow(_) | Type::MutableBorrow(_)) {
                    let binding = self
                        .reference_bindings
                        .iter()
                        .rev()
                        .find(|binding| binding.local == local.id)
                        .cloned()
                        .ok_or_else(|| {
                            self.diagnostic(
                                "HRT3120",
                                format!("reference local '{name}' has no known loan provenance"),
                            )
                        })?;
                    self.instructions.push(Instruction::ReferenceRead {
                        result: id,
                        local: local.id,
                        borrow: binding.borrow,
                        kind: binding.kind,
                        ty: local.ty.clone(),
                    });
                } else {
                    self.instructions.push(Instruction::LoadLocal {
                        result: id,
                        local: local.id,
                        ty: local.ty.clone(),
                        access: if local.ty.is_copy() {
                            LocalAccess::Copy
                        } else if borrow_non_copy {
                            LocalAccess::SharedBorrow
                        } else {
                            LocalAccess::Move
                        },
                    });
                }
                Ok(Value { id, ty: local.ty })
            }
            Expression::Binary { op, left, right } => {
                let left = self.lower_expression_with_borrow(left, false)?;
                let right = self.lower_expression_with_borrow(right, false)?;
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
                let value = self.lower_expression_with_borrow(value, false)?;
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
                let left = self.lower_expression_with_borrow(left, true)?;
                let right = self.lower_expression_with_borrow(right, true)?;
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
                let borrow_arguments = matches!(
                    function.as_str(),
                    "print" | "str" | "int" | "float" | "bool"
                );
                let borrowed_loans = arguments
                    .iter()
                    .filter_map(|argument| {
                        let Expression::Name(name) = argument else {
                            return None;
                        };
                        let local = self.lookup_local(name)?;
                        if !matches!(local.ty, Type::Borrow(_) | Type::MutableBorrow(_)) {
                            return None;
                        }
                        self.reference_bindings
                            .iter()
                            .rev()
                            .find(|binding| binding.local == local.id)
                            .map(|binding| binding.borrow)
                    })
                    .collect::<Vec<_>>();
                let borrow_count_before_arguments = self.borrows.len();
                let arguments = arguments
                    .iter()
                    .map(|argument| self.lower_expression_with_borrow(argument, borrow_arguments))
                    .collect::<Result<Vec<_>, _>>()?;
                let mut borrowed_loans = borrowed_loans;
                borrowed_loans.extend(
                    self.borrows[borrow_count_before_arguments..]
                        .iter()
                        .map(|record| record.id),
                );
                borrowed_loans.sort();
                borrowed_loans.dedup();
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
                for borrow in borrowed_loans {
                    self.instructions.push(Instruction::BorrowUse { borrow });
                }
                if let Some(id) = result {
                    Ok(Value { id, ty: returns })
                } else {
                    self.emit_literal(LiteralValue::None, Type::None)
                }
            }
        }
    }

    #[allow(clippy::too_many_lines)]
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
                let local = self.allocate_local(name.clone(), annotation.clone())?;
                if let Expression::Borrow {
                    name: owner_name,
                    mutable,
                } = value
                {
                    let owner = self.lookup_local(owner_name).cloned().ok_or_else(|| {
                        self.diagnostic(
                            "HRT3115",
                            format!("cannot resolve borrow owner '{owner_name}' to a local place"),
                        )
                    })?;
                    let (referent_type, place, parent) = match &owner.ty {
                        Type::Borrow(_) if *mutable => {
                            return Err(self.diagnostic(
                                "HRT3123",
                                "cannot mutably reborrow through a shared reference",
                            ));
                        }
                        Type::Borrow(inner) | Type::MutableBorrow(inner) => {
                            let parent_binding = self
                                .reference_bindings
                                .iter()
                                .rev()
                                .find(|binding| binding.local == owner.id)
                                .cloned()
                                .ok_or_else(|| {
                                    self.diagnostic(
                                        "HRT3124",
                                        "reborrow source has no active loan provenance",
                                    )
                                })?;
                            let parent_record = self
                                .borrows
                                .iter()
                                .find(|record| record.id == parent_binding.borrow)
                                .cloned()
                                .ok_or_else(|| {
                                    self.diagnostic(
                                        "HRT3124",
                                        "reborrow source loan metadata is missing",
                                    )
                                })?;
                            (
                                inner.as_ref().clone(),
                                parent_record.place,
                                Some(parent_binding.borrow),
                            )
                        }
                        _ => (owner.ty.clone(), Place::local(owner.id), None),
                    };
                    let (kind, expected) = if *mutable {
                        (
                            BorrowKind::Mutable,
                            Type::MutableBorrow(Box::new(referent_type)),
                        )
                    } else {
                        (BorrowKind::Shared, Type::Borrow(Box::new(referent_type)))
                    };
                    if *annotation != expected {
                        return Err(self.diagnostic("HRT3116", format!("reference local '{name}' has type {annotation}, but its borrow expression produces {expected}")));
                    }
                    let borrow = BorrowId(self.next_borrow);
                    self.next_borrow = self.next_borrow.checked_add(1).ok_or_else(|| {
                        self.diagnostic("HRT3117", "MIR borrow identifier space exhausted")
                    })?;
                    let region = BorrowRegion {
                        start: self.current_block,
                        end: self.current_block,
                    };
                    let result = self.fresh_value()?;
                    self.borrows.push(BorrowRecord {
                        id: borrow,
                        place: place.clone(),
                        kind,
                        region,
                        parent,
                    });
                    self.reference_bindings.push(ReferenceBinding {
                        local,
                        borrow,
                        kind,
                    });
                    self.instructions.push(Instruction::CreateReference {
                        result,
                        destination: local,
                        borrow,
                        place,
                        kind,
                        region,
                        parent,
                    });
                } else if let Expression::Name(source_name) = value {
                    let source = self.lookup_local(source_name).cloned().ok_or_else(|| {
                        self.diagnostic(
                            "HRT3118",
                            format!("unknown reference source '{source_name}'"),
                        )
                    })?;
                    if let Some(binding) = self
                        .reference_bindings
                        .iter()
                        .rev()
                        .find(|binding| binding.local == source.id)
                        .cloned()
                    {
                        if source.ty != *annotation {
                            return Err(self.diagnostic("HRT3119", format!("reference transfer from '{}' has type {}, destination '{}' has type {}", source_name, source.ty, name, annotation)));
                        }
                        match binding.kind {
                            BorrowKind::Shared => {
                                self.instructions.push(Instruction::CopyReference {
                                    source: source.id,
                                    destination: local,
                                    borrow: binding.borrow,
                                });
                            }
                            BorrowKind::Mutable => {
                                self.instructions.push(Instruction::MoveReference {
                                    source: source.id,
                                    destination: local,
                                    borrow: binding.borrow,
                                });
                            }
                        }
                        self.reference_bindings
                            .push(ReferenceBinding { local, ..binding });
                    } else {
                        let value = self.lower_expression(value)?;
                        self.instructions.push(Instruction::StoreLocal {
                            local,
                            value: value.id,
                        });
                    }
                } else {
                    let value = self.lower_expression(value)?;
                    self.instructions.push(Instruction::StoreLocal {
                        local,
                        value: value.id,
                    });
                }
            }
            Statement::Assign { name, value } => {
                let local = self.lookup_local(name).cloned().ok_or_else(|| {
                    self.diagnostic(
                        "HRT3109",
                        format!("assignment to unknown local '{name}' during MIR lowering"),
                    )
                })?;
                if let Expression::Borrow {
                    name: owner_name,
                    mutable,
                } = value
                {
                    if let Some(previous) = self
                        .reference_bindings
                        .iter()
                        .rev()
                        .find(|binding| binding.local == local.id)
                        .cloned()
                    {
                        self.instructions.push(Instruction::UnbindReference {
                            local: local.id,
                            borrow: previous.borrow,
                        });
                    }
                    let owner = self.lookup_local(owner_name).cloned().ok_or_else(|| {
                        self.diagnostic(
                            "HRT3115",
                            format!("cannot resolve borrow owner '{owner_name}' to a local place"),
                        )
                    })?;
                    let (kind, expected) = if *mutable {
                        (
                            BorrowKind::Mutable,
                            Type::MutableBorrow(Box::new(owner.ty.clone())),
                        )
                    } else {
                        (BorrowKind::Shared, Type::Borrow(Box::new(owner.ty.clone())))
                    };
                    if local.ty != expected {
                        return Err(self.diagnostic("HRT3116", format!("reference local '{name}' has type {}, but its borrow expression produces {expected}", local.ty)));
                    }
                    let borrow = BorrowId(self.next_borrow);
                    self.next_borrow = self.next_borrow.checked_add(1).ok_or_else(|| {
                        self.diagnostic("HRT3117", "MIR borrow identifier space exhausted")
                    })?;
                    let region = BorrowRegion {
                        start: self.current_block,
                        end: self.current_block,
                    };
                    let place = Place::local(owner.id);
                    let result = self.fresh_value()?;
                    self.borrows.push(BorrowRecord {
                        id: borrow,
                        place: place.clone(),
                        kind,
                        region,
                        parent: None,
                    });
                    self.reference_bindings.push(ReferenceBinding {
                        local: local.id,
                        borrow,
                        kind,
                    });
                    self.instructions.push(Instruction::CreateReference {
                        result,
                        destination: local.id,
                        borrow,
                        place,
                        kind,
                        region,
                        parent: None,
                    });
                } else if let Expression::Name(source_name) = value {
                    let source = self.lookup_local(source_name).cloned().ok_or_else(|| {
                        self.diagnostic(
                            "HRT3118",
                            format!("unknown reference source '{source_name}'"),
                        )
                    })?;
                    if let Some(binding) = self
                        .reference_bindings
                        .iter()
                        .rev()
                        .find(|binding| binding.local == source.id)
                        .cloned()
                    {
                        if source.id != local.id
                            && let Some(previous) = self
                                .reference_bindings
                                .iter()
                                .rev()
                                .find(|binding| binding.local == local.id)
                                .cloned()
                        {
                            self.instructions.push(Instruction::UnbindReference {
                                local: local.id,
                                borrow: previous.borrow,
                            });
                        }
                        if source.ty != local.ty {
                            return Err(self.diagnostic("HRT3119", format!("reference assignment from '{}' has type {}, destination '{}' has type {}", source_name, source.ty, name, local.ty)));
                        }
                        match binding.kind {
                            BorrowKind::Shared => {
                                self.instructions.push(Instruction::CopyReference {
                                    source: source.id,
                                    destination: local.id,
                                    borrow: binding.borrow,
                                });
                            }
                            BorrowKind::Mutable => {
                                self.instructions.push(Instruction::MoveReference {
                                    source: source.id,
                                    destination: local.id,
                                    borrow: binding.borrow,
                                });
                            }
                        }
                        self.reference_bindings.push(ReferenceBinding {
                            local: local.id,
                            ..binding
                        });
                    } else {
                        let value = self.lower_expression(value)?;
                        self.instructions.push(Instruction::StoreLocal {
                            local: local.id,
                            value: value.id,
                        });
                    }
                } else {
                    let value = self.lower_expression(value)?;
                    self.instructions.push(Instruction::StoreLocal {
                        local: local.id,
                        value: value.id,
                    });
                }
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
        let convergence_error = self.diagnostic(
            "HRT3120",
            "MIR non-lexical loan-ending analysis did not converge",
        );
        let mut function = Function {
            name: self.source.name.clone(),
            parameters,
            returns: self.source.returns.clone(),
            locals: self.locals,
            borrows: self.borrows,
            reference_bindings: self.reference_bindings,
            blocks: self.blocks,
            entry: BlockId(0),
        };
        // Recompute active-loan dataflow after each insertion round. A round
        // may end a loan on each incoming branch, so joins must not reuse the
        // pre-rewrite may-active state.
        let max_rounds = function
            .blocks
            .len()
            .saturating_mul(function.borrows.len().max(1))
            .saturating_add(1);
        let mut converged = false;
        for _ in 0..max_rounds {
            if !insert_non_lexical_end_borrows(&mut function) {
                converged = true;
                break;
            }
        }
        if !converged {
            return Err(convergence_error);
        }
        infer_single_exit_borrow_regions(&mut function);
        elaborate_simple_drops(&mut function);
        Ok(function)
    }
}

/// Insert `EndBorrow` at the final CFG point where a loan can still be used.
///
/// This is a backward may-liveness analysis over `BorrowIds` combined with a
/// forward may-active analysis. Joins union predecessor facts, so a loan is
/// retained whenever any reachable path can still use it. It deliberately
/// handles loan identity rather than counting aliases globally.
/// Refine provisional region endpoints when NLL proves one unique final
/// `EndBorrow` block. Multiple path-specific end blocks retain the conservative
/// provisional endpoint until edge-sensitive region sets are represented.
fn infer_single_exit_borrow_regions(function: &mut Function) {
    let mut endings = BTreeMap::<BorrowId, BTreeSet<BlockId>>::new();
    for block in &function.blocks {
        for instruction in &block.instructions {
            if let Instruction::EndBorrow { borrow } = instruction {
                endings.entry(*borrow).or_default().insert(block.id);
            }
        }
    }
    let inferred_ends = function
        .borrows
        .iter()
        .filter_map(|record| {
            endings
                .get(&record.id)
                .filter(|blocks| blocks.len() == 1)
                .and_then(|blocks| blocks.first())
                .map(|end| (record.id, *end))
        })
        .collect::<BTreeMap<_, _>>();

    for record in &mut function.borrows {
        if let Some(end) = inferred_ends.get(&record.id) {
            record.region.end = *end;
        }
    }
    for block in &mut function.blocks {
        for instruction in &mut block.instructions {
            match instruction {
                Instruction::BorrowLocal { borrow, region, .. }
                | Instruction::CreateReference { borrow, region, .. } => {
                    if let Some(end) = inferred_ends.get(borrow) {
                        region.end = *end;
                    }
                }
                _ => {}
            }
        }
    }
}

/// Insert path-sensitive drops for owned locals at every normal return.
///
/// The forward analysis tracks *definite* initialization. A local is dropped
/// only when it is initialized on every path reaching that return. This avoids
/// unconditional drops after conditional initialization or moves. Projected
/// moves remain conservative: locals touched by a projected move are excluded
/// until field-level drop glue and flags are available.
fn apply_drop_state_transfer(state: &mut BTreeMap<LocalId, bool>, instruction: &Instruction) {
    match instruction {
        Instruction::LoadLocal {
            local,
            access: LocalAccess::Move,
            ..
        }
        | Instruction::UnbindReference { local, .. }
        | Instruction::DropLocal { local } => {
            state.insert(*local, false);
        }
        Instruction::StoreLocal { local, .. }
        | Instruction::CreateReference {
            destination: local, ..
        }
        | Instruction::CopyReference {
            destination: local, ..
        } => {
            state.insert(*local, true);
        }
        Instruction::MoveReference {
            source,
            destination,
            ..
        } => {
            state.insert(*source, false);
            state.insert(*destination, true);
        }
        Instruction::StorePlace { place, .. } if place.projections.is_empty() => {
            state.insert(place.local, true);
        }
        Instruction::MovePlace { place } if place.projections.is_empty() => {
            state.insert(place.local, false);
        }
        _ => {}
    }
}

fn drop_state_after_instructions(
    mut state: BTreeMap<LocalId, bool>,
    instructions: &[Instruction],
) -> BTreeMap<LocalId, bool> {
    for instruction in instructions {
        apply_drop_state_transfer(&mut state, instruction);
    }
    state
}

fn compute_drop_entry_states(
    function: &Function,
    blocks: &BTreeMap<BlockId, &BasicBlock>,
    all_locals: &BTreeSet<LocalId>,
) -> BTreeMap<BlockId, BTreeMap<LocalId, bool>> {
    let initial = function
        .locals
        .iter()
        .map(|local| (local.id, local.parameter_index.is_some()))
        .collect::<BTreeMap<_, _>>();
    let mut incoming = BTreeMap::from([(function.entry, initial)]);
    let mut pending = vec![function.entry];
    let mut iterations = 0usize;
    let limit = blocks
        .len()
        .saturating_mul(all_locals.len().max(1))
        .saturating_mul(8)
        .max(32);

    while let Some(id) = pending.pop() {
        iterations += 1;
        if iterations > limit {
            break;
        }
        let Some(block) = blocks.get(&id) else {
            continue;
        };
        let Some(state) = incoming.get(&id).cloned() else {
            continue;
        };
        let state = drop_state_after_instructions(state, &block.instructions);
        let targets = match block.terminator {
            Terminator::Jump(target) => vec![target],
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => vec![then_block, else_block],
            Terminator::Return(_) | Terminator::Unreachable => Vec::new(),
        };
        for target in targets {
            if !blocks.contains_key(&target) {
                continue;
            }
            let changed = if let Some(old) = incoming.get_mut(&target) {
                let mut changed = false;
                for local in all_locals {
                    let before = old.get(local).copied().unwrap_or(false);
                    let after = before && state.get(local).copied().unwrap_or(false);
                    if before != after {
                        old.insert(*local, after);
                        changed = true;
                    }
                }
                changed
            } else {
                incoming.insert(target, state.clone());
                true
            };
            if changed {
                pending.push(target);
            }
        }
    }
    incoming
}

/// Insert path-sensitive drops for owned locals at every normal return.
///
/// The forward analysis tracks *definite* initialization. A local is dropped
/// only when it is initialized on every path reaching that return. This avoids
/// unconditional drops after conditional initialization or moves. Projected
/// moves remain conservative: locals touched by a projected move are excluded
/// until field-level drop glue and flags are available.
fn elaborate_simple_drops(function: &mut Function) {
    let droppable = function
        .locals
        .iter()
        .filter(|local| local.ty.properties().needs_drop)
        .map(|local| local.id)
        .collect::<Vec<_>>();
    if droppable.is_empty()
        || !function
            .blocks
            .iter()
            .any(|block| block.id == function.entry)
    {
        return;
    }

    let excluded = function
        .blocks
        .iter()
        .flat_map(|block| &block.instructions)
        .filter_map(|instruction| match instruction {
            Instruction::MovePlace { place } | Instruction::DropPlace { place }
                if !place.projections.is_empty() =>
            {
                Some(place.local)
            }
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    let blocks = function
        .blocks
        .iter()
        .map(|block| (block.id, block))
        .collect::<BTreeMap<_, _>>();
    let all_locals = function
        .locals
        .iter()
        .map(|local| local.id)
        .collect::<BTreeSet<_>>();
    let incoming = compute_drop_entry_states(function, &blocks, &all_locals);

    for block in &mut function.blocks {
        if !matches!(block.terminator, Terminator::Return(_)) {
            continue;
        }
        let Some(state) = incoming.get(&block.id).cloned() else {
            continue;
        };
        let state = drop_state_after_instructions(state, &block.instructions);
        let already_dropped = block
            .instructions
            .iter()
            .filter_map(|instruction| match instruction {
                Instruction::DropLocal { local } => Some(*local),
                _ => None,
            })
            .collect::<BTreeSet<_>>();
        let drops = droppable
            .iter()
            .rev()
            .filter(|local| {
                !excluded.contains(local)
                    && !already_dropped.contains(local)
                    && state.get(local).copied().unwrap_or(false)
            })
            .copied()
            .map(|local| Instruction::DropLocal { local })
            .collect::<Vec<_>>();
        block.instructions.extend(drops);
    }
}

fn borrow_depth(records: &[BorrowRecord], borrow: BorrowId) -> usize {
    let mut depth = 0;
    let mut current = records
        .iter()
        .find(|record| record.id == borrow)
        .and_then(|record| record.parent);
    while let Some(parent) = current {
        depth += 1;
        current = records
            .iter()
            .find(|record| record.id == parent)
            .and_then(|record| record.parent);
    }
    depth
}

fn add_borrow_ancestors(records: &[BorrowRecord], borrow: BorrowId, live: &mut BTreeSet<BorrowId>) {
    let mut current = records
        .iter()
        .find(|record| record.id == borrow)
        .and_then(|record| record.parent);
    while let Some(parent) = current {
        if !live.insert(parent) {
            break;
        }
        current = records
            .iter()
            .find(|record| record.id == parent)
            .and_then(|record| record.parent);
    }
}

fn build_borrow_cfg(function: &Function) -> (BTreeSet<BlockId>, BTreeMap<BlockId, Vec<BlockId>>) {
    let block_ids = function
        .blocks
        .iter()
        .map(|block| block.id)
        .collect::<BTreeSet<_>>();
    let successors = function
        .blocks
        .iter()
        .map(|block| {
            let targets = match block.terminator {
                Terminator::Jump(target) => vec![target],
                Terminator::Branch {
                    then_block,
                    else_block,
                    ..
                } => vec![then_block, else_block],
                Terminator::Return(_) | Terminator::Unreachable => Vec::new(),
            };
            (
                block.id,
                targets
                    .into_iter()
                    .filter(|target| block_ids.contains(target))
                    .collect(),
            )
        })
        .collect();
    (block_ids, successors)
}

fn collect_borrow_uses_and_defs(
    function: &Function,
) -> (
    BTreeMap<BlockId, BTreeSet<BorrowId>>,
    BTreeMap<BlockId, BTreeSet<BorrowId>>,
) {
    let mut uses = BTreeMap::new();
    let mut defs = BTreeMap::new();
    for block in &function.blocks {
        let mut block_uses = BTreeSet::new();
        let mut block_defs = BTreeSet::new();
        for instruction in &block.instructions {
            match instruction {
                Instruction::CreateReference { borrow, parent, .. } => {
                    if let Some(parent) = parent
                        && !block_defs.contains(parent)
                    {
                        block_uses.insert(*parent);
                    }
                    block_defs.insert(*borrow);
                }
                Instruction::BorrowUse { borrow }
                | Instruction::ReferenceRead { borrow, .. }
                | Instruction::DereferenceReference { borrow, .. }
                | Instruction::CopyReference { borrow, .. }
                | Instruction::MoveReference { borrow, .. }
                | Instruction::UnbindReference { borrow, .. } => {
                    if !block_defs.contains(borrow) {
                        block_uses.insert(*borrow);
                    }
                }
                Instruction::BorrowLocal { borrow, .. } | Instruction::EndBorrow { borrow } => {
                    block_defs.insert(*borrow);
                }
                _ => {}
            }
        }
        let mut expanded_uses = block_uses.clone();
        for borrow in block_uses {
            add_borrow_ancestors(&function.borrows, borrow, &mut expanded_uses);
        }
        uses.insert(block.id, expanded_uses);
        defs.insert(block.id, block_defs);
    }
    (uses, defs)
}

fn compute_backward_borrow_liveness(
    function: &Function,
    successors: &BTreeMap<BlockId, Vec<BlockId>>,
    uses: &BTreeMap<BlockId, BTreeSet<BorrowId>>,
    defs: &BTreeMap<BlockId, BTreeSet<BorrowId>>,
) -> (
    BTreeMap<BlockId, BTreeSet<BorrowId>>,
    BTreeMap<BlockId, BTreeSet<BorrowId>>,
) {
    let mut live_in = function
        .blocks
        .iter()
        .map(|block| (block.id, BTreeSet::new()))
        .collect::<BTreeMap<_, _>>();
    let mut live_out = live_in.clone();
    loop {
        let mut changed = false;
        for block in function.blocks.iter().rev() {
            let out = successors
                .get(&block.id)
                .into_iter()
                .flatten()
                .flat_map(|successor| live_in.get(successor).into_iter().flatten().copied())
                .collect::<BTreeSet<_>>();
            let mut input = uses.get(&block.id).cloned().unwrap_or_default();
            input.extend(out.difference(&defs[&block.id]).copied());
            if live_out.get(&block.id) != Some(&out) {
                live_out.insert(block.id, out);
                changed = true;
            }
            if live_in.get(&block.id) != Some(&input) {
                live_in.insert(block.id, input);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    (live_in, live_out)
}

fn collect_existing_borrow_endings(function: &Function) -> BTreeMap<BlockId, BTreeSet<BorrowId>> {
    function
        .blocks
        .iter()
        .map(|block| {
            let endings = block
                .instructions
                .iter()
                .filter_map(|instruction| match instruction {
                    Instruction::EndBorrow { borrow } => Some(*borrow),
                    _ => None,
                })
                .collect();
            (block.id, endings)
        })
        .collect()
}

fn compute_forward_active_borrows(
    function: &Function,
    successors: &BTreeMap<BlockId, Vec<BlockId>>,
) -> (
    BTreeMap<BlockId, BTreeSet<BorrowId>>,
    BTreeMap<BlockId, BTreeSet<BorrowId>>,
) {
    let mut active_in = function
        .blocks
        .iter()
        .map(|block| (block.id, BTreeSet::new()))
        .collect::<BTreeMap<_, _>>();
    let mut active_out = active_in.clone();
    loop {
        let mut changed = false;
        for block in &function.blocks {
            let mut incoming = BTreeSet::new();
            if block.id != function.entry {
                for (predecessor, targets) in successors {
                    if targets.contains(&block.id) {
                        incoming.extend(active_out.get(predecessor).into_iter().flatten().copied());
                    }
                }
            }
            let mut outgoing = incoming.clone();
            for instruction in &block.instructions {
                match instruction {
                    Instruction::CreateReference { borrow, .. }
                    | Instruction::BorrowLocal { borrow, .. } => {
                        outgoing.insert(*borrow);
                    }
                    Instruction::EndBorrow { borrow } => {
                        outgoing.remove(borrow);
                    }
                    _ => {}
                }
            }
            if active_in.get(&block.id) != Some(&incoming) {
                active_in.insert(block.id, incoming);
                changed = true;
            }
            if active_out.get(&block.id) != Some(&outgoing) {
                active_out.insert(block.id, outgoing);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    (active_in, active_out)
}

fn remove_redundant_borrow_endings(
    function: &mut Function,
    active_in: &BTreeMap<BlockId, BTreeSet<BorrowId>>,
) -> bool {
    let mut removed = false;
    for block in &mut function.blocks {
        let mut active = active_in.get(&block.id).cloned().unwrap_or_default();
        block.instructions.retain(|instruction| match instruction {
            Instruction::CreateReference { borrow, .. }
            | Instruction::BorrowLocal { borrow, .. } => {
                active.insert(*borrow);
                true
            }
            Instruction::EndBorrow { borrow } => {
                let was_active = active.remove(borrow);
                removed |= !was_active;
                was_active
            }
            _ => true,
        });
    }
    removed
}

fn rewrite_borrow_endings(
    function: &mut Function,
    live_in: &BTreeMap<BlockId, BTreeSet<BorrowId>>,
    live_out: &BTreeMap<BlockId, BTreeSet<BorrowId>>,
    active_in: &BTreeMap<BlockId, BTreeSet<BorrowId>>,
    existing_endings: &BTreeMap<BlockId, BTreeSet<BorrowId>>,
) -> bool {
    let mut changed = false;
    for block in &mut function.blocks {
        let mut live = live_out.get(&block.id).cloned().unwrap_or_default();
        let mut live_after = vec![BTreeSet::new(); block.instructions.len()];
        for (index, instruction) in block.instructions.iter().enumerate().rev() {
            live_after[index].clone_from(&live);
            match instruction {
                Instruction::CreateReference { borrow, parent, .. } => {
                    live.remove(borrow);
                    if let Some(parent) = parent {
                        live.insert(*parent);
                    }
                }
                Instruction::BorrowLocal { borrow, .. } | Instruction::EndBorrow { borrow } => {
                    live.remove(borrow);
                }
                Instruction::BorrowUse { borrow }
                | Instruction::ReferenceRead { borrow, .. }
                | Instruction::DereferenceReference { borrow, .. }
                | Instruction::CopyReference { borrow, .. }
                | Instruction::MoveReference { borrow, .. }
                | Instruction::UnbindReference { borrow, .. } => {
                    live.insert(*borrow);
                    add_borrow_ancestors(&function.borrows, *borrow, &mut live);
                }
                _ => {}
            }
        }

        let mut active = active_in.get(&block.id).cloned().unwrap_or_default();
        let mut rewritten = Vec::with_capacity(block.instructions.len() + active.len());
        let mut entry_endings = active
            .iter()
            .copied()
            .filter(|borrow| {
                !live_in
                    .get(&block.id)
                    .is_some_and(|set| set.contains(borrow))
                    && !existing_endings
                        .get(&block.id)
                        .is_some_and(|set| set.contains(borrow))
            })
            .collect::<Vec<_>>();
        entry_endings
            .sort_by_key(|borrow| std::cmp::Reverse(borrow_depth(&function.borrows, *borrow)));
        for borrow in entry_endings {
            rewritten.push(Instruction::EndBorrow { borrow });
            changed = true;
            active.remove(&borrow);
        }
        for (index, instruction) in block.instructions.iter().cloned().enumerate() {
            match &instruction {
                Instruction::CreateReference { borrow, .. }
                | Instruction::BorrowLocal { borrow, .. } => {
                    active.insert(*borrow);
                }
                Instruction::EndBorrow { borrow } => {
                    active.remove(borrow);
                }
                _ => {}
            }
            rewritten.push(instruction);
            let after = &live_after[index];
            let mut ending = active
                .iter()
                .filter(|borrow| {
                    !after.contains(borrow)
                        && !existing_endings
                            .get(&block.id)
                            .is_some_and(|set| set.contains(borrow))
                })
                .copied()
                .collect::<Vec<_>>();
            ending
                .sort_by_key(|borrow| std::cmp::Reverse(borrow_depth(&function.borrows, *borrow)));
            for borrow in ending {
                rewritten.push(Instruction::EndBorrow { borrow });
                changed = true;
                active.remove(&borrow);
            }
        }
        block.instructions = rewritten;
    }
    changed
}

fn insert_non_lexical_end_borrows(function: &mut Function) -> bool {
    let (block_ids, successors) = build_borrow_cfg(function);
    if !block_ids.contains(&function.entry) {
        return false;
    }
    let (uses, defs) = collect_borrow_uses_and_defs(function);
    let (live_in, live_out) = compute_backward_borrow_liveness(function, &successors, &uses, &defs);
    let existing_endings = collect_existing_borrow_endings(function);
    let (active_in, _) = compute_forward_active_borrows(function, &successors);
    if remove_redundant_borrow_endings(function, &active_in) {
        return true;
    }
    rewrite_borrow_endings(function, &live_in, &live_out, &active_in, &existing_endings)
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
    fn lowers_source_shared_borrow_to_reference_mir() {
        let mir = lower(
            "def main() -> int:\n    owner: int = 7\n    view: Borrow[int] = borrow(owner)\n    return 0\n",
        )
        .expect("a local shared borrow should lower to MIR");
        let function = &mir.functions[0];
        assert_eq!(function.borrows.len(), 1);
        assert_eq!(function.reference_bindings.len(), 1);
        assert!(
            function.blocks[0]
                .instructions
                .iter()
                .any(|instruction| matches!(
                    instruction,
                    Instruction::CreateReference {
                        borrow: BorrowId(0),
                        kind: BorrowKind::Shared,
                        place,
                        ..
                    } if place == &Place::local(LocalId(0))
                ))
        );
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_source_mutable_borrow_to_reference_mir() {
        let mir = lower(
            "def main() -> int:\n    owner: int = 7\n    view: MutableBorrow[int] = borrow_mut(owner)\n    return 0\n",
        )
        .expect("a local mutable borrow should lower to MIR");
        let function = &mir.functions[0];
        assert_eq!(function.borrows.len(), 1);
        assert_eq!(function.reference_bindings.len(), 1);
        assert!(
            function.blocks[0]
                .instructions
                .iter()
                .any(|instruction| matches!(
                    instruction,
                    Instruction::CreateReference {
                        borrow: BorrowId(0),
                        kind: BorrowKind::Mutable,
                        ..
                    }
                ))
        );
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_shared_reference_alias_as_identity_preserving_copy() {
        let mir = lower(
            "def main() -> int:\n    owner: int = 7\n    first: Borrow[int] = borrow(owner)\n    second: Borrow[int] = first\n    return 0\n",
        )
        .expect("shared reference alias should lower");
        let function = &mir.functions[0];
        assert!(
            function.blocks[0]
                .instructions
                .iter()
                .any(|instruction| matches!(
                    instruction,
                    Instruction::CopyReference {
                        source: LocalId(1),
                        destination: LocalId(2),
                        borrow: BorrowId(0)
                    }
                ))
        );
    }

    #[test]
    fn lowers_reference_reassignment_and_ends_replaced_last_loan() {
        let mir = lower(
            "def main() -> int:\n    first_owner: int = 7\n    second_owner: int = 9\n    view: Borrow[int] = borrow(first_owner)\n    view = borrow(second_owner)\n    exclusive: MutableBorrow[int] = borrow_mut(first_owner)\n    return 0\n",
        )
        .expect("reference reassignment should lower with explicit old-loan end");
        let function = &mir.functions[0];
        assert_eq!(function.borrows.len(), 3);
        assert!(function.blocks[0].instructions.iter().any(|instruction| {
            matches!(
                instruction,
                Instruction::EndBorrow {
                    borrow: BorrowId(0)
                }
            )
        }));
        let unbind_index = function.blocks[0]
            .instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    Instruction::UnbindReference {
                        local: LocalId(2),
                        borrow: BorrowId(0)
                    }
                )
            })
            .expect("old reference binding must be unbound");
        let end_index = function.blocks[0]
            .instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    Instruction::EndBorrow {
                        borrow: BorrowId(0)
                    }
                )
            })
            .expect("old loan must end after unbinding");
        let replacement_index = function.blocks[0]
            .instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    Instruction::CreateReference {
                        destination: LocalId(2),
                        borrow: BorrowId(1),
                        kind: BorrowKind::Shared,
                        ..
                    }
                )
            })
            .expect("new reference must be created after the old loan ends");
        assert!(unbind_index < end_index && end_index < replacement_index);
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn inserts_end_borrow_after_last_reference_use() {
        let mir = lower(
            "def main() -> int:\n    owner: int = 1\n    view: Borrow[int] = borrow(owner)\n    print(view)\n    owner = 2\n    return 0\n",
        )
        .expect("a borrow should end after its final reference read");
        let instructions = &mir.functions[0].blocks[0].instructions;
        let read_index = instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    Instruction::ReferenceRead {
                        borrow: BorrowId(0),
                        ..
                    }
                )
            })
            .expect("reference read");
        let call_index = instructions
            .iter()
            .position(|instruction| matches!(instruction, Instruction::Call { function, .. } if function == "print"))
            .expect("print call consuming the reference");
        let borrow_use_index = instructions[call_index + 1..]
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    Instruction::BorrowUse {
                        borrow: BorrowId(0)
                    }
                )
            })
            .map(|index| call_index + 1 + index)
            .expect("loan use marker after call");
        assert!(borrow_use_index > read_index);
        assert!(matches!(
            instructions.get(borrow_use_index + 1),
            Some(Instruction::EndBorrow {
                borrow: BorrowId(0)
            })
        ));
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn ends_loan_on_branch_path_without_future_reference_use() {
        let mir = lower(
            "def main(flag: bool) -> int:\n    owner: int = 1\n    view: Borrow[int] = borrow(owner)\n    if flag:\n        print(view)\n    owner = 2\n    return 0\n",
        )
        .expect("branch-specific final use should lower");
        let function = &mir.functions[0];
        let branch_end_count = function
            .blocks
            .iter()
            .filter(|block| {
                block.instructions.iter().any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::EndBorrow {
                            borrow: BorrowId(0)
                        }
                    )
                })
            })
            .count();
        assert!(
            branch_end_count >= 2,
            "expected path-specific loan endings in both branch paths"
        );
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn ends_loop_carried_loan_after_loop_exit() {
        let mir = lower(
            "def main(flag: bool) -> int:\n    owner: int = 1\n    view: Borrow[int] = borrow(owner)\n    while flag:\n        print(view)\n        flag = False\n    owner = 2\n    return 0\n",
        )
        .expect("loop-carried borrow should end after the loop");
        let function = &mir.functions[0];
        let exit_has_end = function.blocks.iter().any(|block| {
            block.instructions.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::EndBorrow {
                        borrow: BorrowId(0)
                    }
                )
            }) && matches!(
                block.terminator,
                Terminator::Jump(_) | Terminator::Return(_)
            )
        });
        assert!(exit_has_end, "expected an EndBorrow on the post-loop path");
        let record = function
            .borrows
            .iter()
            .find(|record| record.id == BorrowId(0))
            .expect("canonical loan record");
        assert!(function.blocks.iter().flat_map(|block| &block.instructions).any(
            |instruction| matches!(instruction, Instruction::CreateReference { borrow: BorrowId(0), region, .. } if region == &record.region)
        ));
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_mutable_reference_alias_as_move() {
        let mir = lower(
            "def main() -> int:\n    owner: int = 7\n    first: MutableBorrow[int] = borrow_mut(owner)\n    second: MutableBorrow[int] = first\n    return 0\n",
        )
        .expect("mutable reference alias should lower");
        let function = &mir.functions[0];
        assert!(
            function.blocks[0]
                .instructions
                .iter()
                .any(|instruction| matches!(
                    instruction,
                    Instruction::MoveReference {
                        source: LocalId(1),
                        destination: LocalId(2),
                        borrow: BorrowId(0)
                    }
                ))
        );
    }

    #[test]
    fn lowers_reference_read_with_explicit_loan_provenance() {
        let mir = lower(
            "def main() -> int:\n    owner: int = 7\n    view: Borrow[int] = borrow(owner)\n    print(view)\n    return 0\n",
        )
        .expect("reference read should preserve its loan provenance");
        assert!(
            mir.functions[0].blocks[0]
                .instructions
                .iter()
                .any(|instruction| matches!(
                    instruction,
                    Instruction::ReferenceRead {
                        local: LocalId(1),
                        borrow: BorrowId(0),
                        kind: BorrowKind::Shared,
                        ..
                    }
                ))
        );
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_direct_borrow_expression_as_borrowed_call_argument() {
        let source = "def inspect(value: Borrow[int]) -> int:\n    return deref(value)\n\ndef main() -> int:\n    owner: int = 9\n    return inspect(borrow(owner))\n";
        let mir = lower(source).expect("direct borrow call argument should lower");
        let caller = mir
            .functions
            .iter()
            .find(|function| function.name == "main")
            .expect("main");
        assert!(
            caller.blocks[0]
                .instructions
                .iter()
                .any(|instruction| matches!(
                    instruction,
                    Instruction::BorrowUse {
                        borrow: BorrowId(0)
                    }
                ))
        );
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_call_with_borrowed_parameter_and_keeps_caller_loan_live() {
        let source = "def inspect(value: Borrow[int]) -> int:\n    return deref(value)\n\ndef main() -> int:\n    owner: int = 9\n    view: Borrow[int] = borrow(owner)\n    return inspect(view)\n";
        let mir = lower(source).expect("borrowed parameter call should lower");
        let caller = mir
            .functions
            .iter()
            .find(|function| function.name == "main")
            .expect("main");
        let call = caller.blocks[0].instructions.iter().position(|instruction| matches!(instruction, Instruction::Call { function, .. } if function == "inspect")).expect("borrowed call");
        let use_after_call = caller.blocks[0]
            .instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    Instruction::BorrowUse {
                        borrow: BorrowId(0)
                    }
                )
            })
            .expect("call must retain caller loan");
        assert!(use_after_call > call);
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn inserts_deterministic_drop_for_simple_owned_local() {
        let mir = lower("def main() -> None:\n    value: str = \"owned\"\n    return\n")
            .expect("simple owned local should lower");
        let instructions = &mir.functions[0].blocks[0].instructions;
        let store = instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    Instruction::StoreLocal {
                        local: LocalId(0),
                        ..
                    }
                )
            })
            .expect("local initialization");
        let drop = instructions
            .iter()
            .position(|instruction| {
                matches!(instruction, Instruction::DropLocal { local: LocalId(0) })
            })
            .expect("drop elaboration");
        assert!(
            drop > store,
            "drop must happen after initialization and body use"
        );
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn inserts_owned_local_drops_on_each_initialized_cfg_return() {
        let mir = lower("def main(flag: bool) -> None:\n    value: str = \"owned\"\n    if flag:\n        return\n    return\n")
            .expect("multi-block owned local should lower");
        let returns = mir.functions[0]
            .blocks
            .iter()
            .filter(|block| matches!(block.terminator, Terminator::Return(_)))
            .collect::<Vec<_>>();
        assert!(
            returns.len() >= 2,
            "fixture must contain early and final returns"
        );
        for block in returns {
            assert!(
                block.instructions.iter().any(|instruction| matches!(
                    instruction,
                    Instruction::DropLocal { local: LocalId(1) }
                )),
                "every initialized normal exit must destroy the owned local"
            );
        }
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_shared_reborrow_with_parent_provenance() {
        let mir = lower("def main() -> int:\n    owner: int = 7\n    parent: MutableBorrow[int] = borrow_mut(owner)\n    child: Borrow[int] = borrow(parent)\n    return deref(child)\n")
            .expect("shared reborrow from mutable parent should lower");
        let function = &mir.functions[0];
        assert!(
            function
                .borrows
                .iter()
                .any(|record| record.id == BorrowId(1) && record.parent == Some(BorrowId(0)))
        );
        let instructions = &function.blocks[0].instructions;
        let child_end = instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    Instruction::EndBorrow {
                        borrow: BorrowId(1)
                    }
                )
            })
            .expect("child loan must end");
        let parent_end = instructions
            .iter()
            .position(|instruction| {
                matches!(
                    instruction,
                    Instruction::EndBorrow {
                        borrow: BorrowId(0)
                    }
                )
            })
            .expect("parent loan must end");
        assert!(
            child_end < parent_end,
            "child must end before its parent resumes and ends"
        );
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_dereference_with_referent_type_and_loan_provenance() {
        let mir = lower(
            "def main() -> int:\n    owner: int = 42\n    view: Borrow[int] = borrow(owner)\n    return deref(view)\n",
        )
        .expect("dereference should preserve the originating loan");
        assert!(
            mir.functions[0].blocks[0]
                .instructions
                .iter()
                .any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::DereferenceReference {
                            local: LocalId(1),
                            borrow: BorrowId(0),
                            kind: BorrowKind::Shared,
                            ty: Type::Int,
                            ..
                        }
                    )
                })
        );
        assert!(verify_module(&mir).is_ok());
    }

    #[test]
    fn lowers_mutable_reference_read_with_explicit_loan_provenance() {
        let mir = lower(
            "def main() -> int:\n    owner: int = 7\n    view: MutableBorrow[int] = borrow_mut(owner)\n    print(view)\n    return 0\n",
        )
        .expect("mutable reference read should preserve its loan provenance");
        assert!(
            mir.functions[0].blocks[0]
                .instructions
                .iter()
                .any(|instruction| matches!(
                    instruction,
                    Instruction::ReferenceRead {
                        local: LocalId(1),
                        borrow: BorrowId(0),
                        kind: BorrowKind::Mutable,
                        ..
                    }
                ))
        );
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
