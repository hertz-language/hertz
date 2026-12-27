//! Backend-independent control-flow MIR and structural verifier.
use hertz_diagnostics::Diagnostic;
use hertz_semantic::{BinaryOperator, Comparison, UnaryOperator};
use hertz_types::Type;
use std::collections::{BTreeMap, BTreeSet};

mod lower;
pub use lower::lower_module;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BlockId(pub u32);
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Module {
    pub functions: Vec<Function>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Function {
    pub name: String,
    pub parameters: Vec<Type>,
    pub returns: Type,
    pub locals: Vec<Local>,
    pub blocks: Vec<BasicBlock>,
    pub entry: BlockId,
}
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LocalId(pub u32);
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Local {
    pub id: LocalId,
    pub name: String,
    pub ty: Type,
    pub parameter_index: Option<u32>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LiteralValue {
    None,
    Bool(bool),
    Int(i64),
    Float(u64),
    Str(String),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BasicBlock {
    pub id: BlockId,
    pub instructions: Vec<Instruction>,
    pub terminator: Terminator,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Instruction {
    Constant {
        result: u32,
        ty: Type,
    },
    Literal {
        result: u32,
        value: LiteralValue,
        ty: Type,
    },
    LoadLocal {
        result: u32,
        local: LocalId,
        ty: Type,
    },
    StoreLocal {
        local: LocalId,
        value: u32,
    },
    Binary {
        result: u32,
        op: BinaryOperator,
        ty: Type,
        left: u32,
        right: u32,
    },
    Unary {
        result: u32,
        op: UnaryOperator,
        ty: Type,
        value: u32,
    },
    Compare {
        result: u32,
        op: Comparison,
        left: u32,
        right: u32,
    },
    Call {
        result: Option<u32>,
        function: String,
        arguments: Vec<u32>,
        returns: Type,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Terminator {
    Return(Option<u32>),
    Jump(BlockId),
    Branch {
        condition: u32,
        then_block: BlockId,
        else_block: BlockId,
    },
    Unreachable,
}

/// Check function, local, value, type and control-flow references in a MIR module.
///
/// # Errors
/// Returns one or more verifier diagnostics when the module violates MIR invariants.
pub fn verify_module(module: &Module) -> Result<(), Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let functions: BTreeMap<_, _> = module
        .functions
        .iter()
        .map(|function| (function.name.as_str(), function))
        .collect();
    if functions.len() != module.functions.len() {
        errors.push(Diagnostic::error(
            "HRT3001",
            "duplicate function name in MIR module",
        ));
    }
    for function in &module.functions {
        verify_function(function, &functions, &mut errors);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[allow(clippy::too_many_lines)]
fn verify_function(
    function: &Function,
    functions: &BTreeMap<&str, &Function>,
    errors: &mut Vec<Diagnostic>,
) {
    let mut locals = BTreeMap::new();
    let mut parameter_indices = BTreeSet::new();
    for local in &function.locals {
        if locals.insert(local.id, local).is_some() {
            errors.push(Diagnostic::error(
                "HRT3011",
                format!(
                    "function '{}': duplicate local id {}",
                    function.name, local.id.0
                ),
            ));
        }
        if let Some(index) = local.parameter_index
            && (usize::try_from(index).map_or(true, |index| index >= function.parameters.len())
                || function.parameters.get(index as usize) != Some(&local.ty)
                || !parameter_indices.insert(index))
        {
            errors.push(Diagnostic::error(
                "HRT3012",
                format!(
                    "function '{}': invalid parameter local {}",
                    function.name, local.name
                ),
            ));
        }
    }
    if parameter_indices.len() != function.parameters.len() {
        errors.push(Diagnostic::error(
            "HRT3013",
            format!(
                "function '{}': parameter locals do not match function signature",
                function.name
            ),
        ));
    }

    let mut blocks = BTreeMap::new();
    for block in &function.blocks {
        if blocks.insert(block.id, block).is_some() {
            errors.push(Diagnostic::error(
                "HRT3002",
                format!(
                    "function '{}': duplicate block id {}",
                    function.name, block.id.0
                ),
            ));
        }
    }
    if !blocks.contains_key(&function.entry) {
        errors.push(Diagnostic::error(
            "HRT3003",
            format!(
                "function '{}': entry block {} does not exist",
                function.name, function.entry.0
            ),
        ));
    }

    // MIR values are function-unique identifiers, even though this MIR
    // contract intentionally keeps value uses within their defining block.
    let mut function_value_ids = BTreeSet::new();
    for block in &function.blocks {
        for instruction in &block.instructions {
            let result = match instruction {
                Instruction::Constant { result, .. }
                | Instruction::Literal { result, .. }
                | Instruction::LoadLocal { result, .. }
                | Instruction::Binary { result, .. }
                | Instruction::Unary { result, .. }
                | Instruction::Compare { result, .. } => Some(*result),
                Instruction::Call { result, .. } => *result,
                Instruction::StoreLocal { .. } => None,
            };
            if let Some(result) = result
                && !function_value_ids.insert(result)
            {
                errors.push(Diagnostic::error(
                    "HRT3024",
                    format!(
                        "function '{}': SSA value %{} is defined more than once across the function",
                        function.name, result
                    ),
                ));
            }
        }
    }

    // Every block in a function must be reachable from its declared entry.
    // Cross-block data is transported through typed local slots; SSA values
    // are deliberately block-local, so no phi/dominance relation is needed.
    if blocks.contains_key(&function.entry) {
        let mut reachable = BTreeSet::new();
        let mut pending = vec![function.entry];
        while let Some(block_id) = pending.pop() {
            if !reachable.insert(block_id) {
                continue;
            }
            let Some(block) = blocks.get(&block_id) else {
                continue;
            };
            match block.terminator {
                Terminator::Jump(target) => pending.push(target),
                Terminator::Branch {
                    then_block,
                    else_block,
                    ..
                } => {
                    pending.push(then_block);
                    pending.push(else_block);
                }
                Terminator::Return(_) | Terminator::Unreachable => {}
            }
        }
        for block in &function.blocks {
            if !reachable.contains(&block.id) {
                errors.push(Diagnostic::error(
                    "HRT3025",
                    format!(
                        "function '{}': block {} is unreachable from entry block {}",
                        function.name, block.id.0, function.entry.0
                    ),
                ));
            }
        }
    }

    for block in &function.blocks {
        let mut values = BTreeMap::<u32, Type>::new();
        for instruction in &block.instructions {
            match instruction {
                Instruction::Constant { result, ty } => {
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::Literal { result, value, ty } => {
                    let expected = match value {
                        LiteralValue::None => Type::None,
                        LiteralValue::Bool(_) => Type::Bool,
                        LiteralValue::Int(_) => Type::Int,
                        LiteralValue::Float(_) => Type::Float,
                        LiteralValue::Str(_) => Type::Str,
                    };
                    if *ty != expected {
                        errors.push(Diagnostic::error(
                            "HRT3014",
                            format!(
                                "function '{}', block {}: literal type mismatch",
                                function.name, block.id.0
                            ),
                        ));
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::LoadLocal { result, local, ty } => {
                    match locals.get(local) {
                        Some(declaration) if declaration.ty == *ty => {}
                        Some(_) => errors.push(Diagnostic::error(
                            "HRT3015",
                            format!(
                                "function '{}', block {}: load type does not match local {}",
                                function.name, block.id.0, local.0
                            ),
                        )),
                        None => errors.push(Diagnostic::error(
                            "HRT3016",
                            format!(
                                "function '{}', block {}: unknown local {}",
                                function.name, block.id.0, local.0
                            ),
                        )),
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::StoreLocal { local, value } => {
                    let value_type = values.get(value);
                    match locals.get(local) {
                        Some(declaration) if value_type == Some(&declaration.ty) => {}
                        Some(_) => errors.push(Diagnostic::error(
                            "HRT3017",
                            format!(
                                "function '{}', block {}: store value has wrong type for local {}",
                                function.name, block.id.0, local.0
                            ),
                        )),
                        None => errors.push(Diagnostic::error(
                            "HRT3016",
                            format!(
                                "function '{}', block {}: store to unknown local {}",
                                function.name, block.id.0, local.0
                            ),
                        )),
                    }
                    if value_type.is_none() {
                        report_undefined_value(*value, function, block, errors);
                    }
                }
                Instruction::Binary {
                    result,
                    op,
                    ty,
                    left,
                    right,
                } => {
                    let left_type = values.get(left);
                    let right_type = values.get(right);
                    if left_type.is_none() {
                        report_undefined_value(*left, function, block, errors);
                    }
                    if right_type.is_none() {
                        report_undefined_value(*right, function, block, errors);
                    }
                    if let (Some(lhs), Some(rhs)) = (left_type, right_type) {
                        let expected = binary_result_type(*op, lhs, rhs);
                        if expected.as_ref() != Some(ty) {
                            errors.push(Diagnostic::error(
                                "HRT3018",
                                format!("function '{}', block {}: invalid result type {ty} for {op:?} operands {lhs} and {rhs}", function.name, block.id.0),
                            ));
                        }
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::Unary {
                    result,
                    op,
                    ty,
                    value,
                } => {
                    let operand_type = values.get(value);
                    if operand_type.is_none() {
                        report_undefined_value(*value, function, block, errors);
                    }
                    if let Some(actual) = operand_type {
                        let valid = match op {
                            UnaryOperator::Not => *actual == Type::Bool && *ty == Type::Bool,
                            UnaryOperator::Positive | UnaryOperator::Negative => {
                                actual == ty && matches!(actual, Type::Int | Type::Float)
                            }
                        };
                        if !valid {
                            errors.push(Diagnostic::error(
                                "HRT3019",
                                format!(
                                    "function '{}', block {}: invalid unary {op:?} for {actual}",
                                    function.name, block.id.0
                                ),
                            ));
                        }
                    }
                    define_value(&mut values, *result, ty, function, block, errors);
                }
                Instruction::Compare {
                    result,
                    op: _,
                    left,
                    right,
                } => {
                    let left_type = values.get(left);
                    let right_type = values.get(right);
                    if left_type.is_none() {
                        report_undefined_value(*left, function, block, errors);
                    }
                    if right_type.is_none() {
                        report_undefined_value(*right, function, block, errors);
                    }
                    if let (Some(lhs), Some(rhs)) = (left_type, right_type)
                        && (lhs != rhs
                            || !matches!(lhs, Type::Int | Type::Float | Type::Bool | Type::Str))
                    {
                        errors.push(Diagnostic::error("HRT3020", format!("function '{}', block {}: incompatible comparison operands {lhs} and {rhs}", function.name, block.id.0)));
                    }
                    define_value(&mut values, *result, &Type::Bool, function, block, errors);
                }
                Instruction::Call {
                    result,
                    function: callee,
                    arguments,
                    returns,
                } => {
                    let mut actual_types = Vec::with_capacity(arguments.len());
                    for operand in arguments {
                        match values.get(operand) {
                            Some(ty) => actual_types.push(ty.clone()),
                            None => {
                                report_undefined_value(*operand, function, block, errors);
                            }
                        }
                    }
                    if let Some(signature) = functions.get(callee.as_str()) {
                        if actual_types != signature.parameters || *returns != signature.returns {
                            errors.push(Diagnostic::error("HRT3021", format!("function '{}', block {}: call signature mismatch for '{callee}'", function.name, block.id.0)));
                        }
                    } else if !verify_builtin_call(callee, &actual_types, returns) {
                        errors.push(Diagnostic::error("HRT3006", format!("function '{}': call to unknown function or invalid builtin '{callee}'", function.name)));
                    }
                    match (result, returns) {
                        (Some(_id), Type::None) => errors.push(Diagnostic::error("HRT3022", format!("function '{}', block {}: None-returning call '{callee}' must not define an SSA result", function.name, block.id.0))),
                        (Some(id), ty) => define_value(&mut values, *id, ty, function, block, errors),
                        (None, Type::None) => {}
                        (None, _) => errors.push(Diagnostic::error("HRT3023", format!("function '{}', block {}: non-None call '{callee}' is missing its result", function.name, block.id.0))),
                    }
                }
            }
        }
        let targets: Vec<BlockId> = match &block.terminator {
            Terminator::Jump(target) => vec![*target],
            Terminator::Branch {
                condition,
                then_block,
                else_block,
            } => {
                if !matches!(values.get(condition), Some(Type::Bool)) {
                    errors.push(Diagnostic::error(
                        "HRT3007",
                        format!(
                            "function '{}', block {}: branch condition must be bool",
                            function.name, block.id.0
                        ),
                    ));
                }
                vec![*then_block, *else_block]
            }
            Terminator::Return(value) => {
                match (value, &function.returns) {
                    (None, Type::None) => {}
                    (Some(id), expected) if values.get(id) == Some(expected) => {}
                    (Some(id), _) => errors.push(Diagnostic::error("HRT3008", format!("function '{}', block {}: return value %{} is missing or has the wrong type", function.name, block.id.0, id))),
                    (None, _) => errors.push(Diagnostic::error("HRT3009", format!("function '{}', block {}: missing return value", function.name, block.id.0))),
                }
                Vec::new()
            }
            Terminator::Unreachable => Vec::new(),
        };
        for target in targets {
            if !blocks.contains_key(&target) {
                errors.push(Diagnostic::error(
                    "HRT3010",
                    format!(
                        "function '{}', block {}: branch target {} does not exist",
                        function.name, block.id.0, target.0
                    ),
                ));
            }
        }
    }
}

fn define_value(
    values: &mut BTreeMap<u32, Type>,
    id: u32,
    ty: &Type,
    function: &Function,
    block: &BasicBlock,
    errors: &mut Vec<Diagnostic>,
) {
    if values.insert(id, ty.clone()).is_some() {
        errors.push(Diagnostic::error(
            "HRT3004",
            format!(
                "function '{}', block {}: duplicate SSA value %{}",
                function.name, block.id.0, id
            ),
        ));
    }
}

fn report_undefined_value(
    id: u32,
    function: &Function,
    block: &BasicBlock,
    errors: &mut Vec<Diagnostic>,
) {
    errors.push(Diagnostic::error(
        "HRT3005",
        format!(
            "function '{}', block {}: use of undefined value %{}",
            function.name, block.id.0, id
        ),
    ));
}

fn binary_result_type(op: BinaryOperator, left: &Type, right: &Type) -> Option<Type> {
    if left != right {
        return None;
    }
    match op {
        BinaryOperator::Add if *left == Type::Str => Some(Type::Str),
        BinaryOperator::Add | BinaryOperator::Subtract | BinaryOperator::Multiply
            if matches!(left, Type::Int | Type::Float) =>
        {
            Some(left.clone())
        }
        BinaryOperator::Divide if matches!(left, Type::Int | Type::Float) => Some(Type::Float),
        BinaryOperator::FloorDivide | BinaryOperator::Modulo
            if matches!(left, Type::Int | Type::Float) =>
        {
            Some(left.clone())
        }
        _ => None,
    }
}

fn verify_builtin_call(name: &str, arguments: &[Type], returns: &Type) -> bool {
    match name {
        "print" => {
            *returns == Type::None
                && arguments
                    .iter()
                    .all(|ty| matches!(ty, Type::Int | Type::Float | Type::Bool | Type::Str))
        }
        "str" => arguments.len() == 1 && *returns == Type::Str,
        "int" => arguments.len() == 1 && *returns == Type::Int,
        "float" => arguments.len() == 1 && *returns == Type::Float,
        "bool" => arguments.len() == 1 && *returns == Type::Bool,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn function(blocks: Vec<BasicBlock>, returns: Type) -> Module {
        Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![],
                returns,
                locals: vec![],
                blocks,
                entry: BlockId(0),
            }],
        }
    }
    #[test]
    fn accepts_a_well_formed_entry_block() {
        let module = function(
            vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![Instruction::Constant {
                    result: 0,
                    ty: Type::Int,
                }],
                terminator: Terminator::Return(Some(0)),
            }],
            Type::Int,
        );
        assert!(verify_module(&module).is_ok());
    }
    #[test]
    fn rejects_missing_entry_block() {
        let module = function(vec![], Type::None);
        let errors = verify_module(&module).expect_err("missing entry must fail");
        assert!(errors.iter().any(|e| e.code == "HRT3003"));
    }
    #[test]
    fn rejects_undefined_values_and_missing_branch_targets() {
        let module = function(
            vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![],
                terminator: Terminator::Return(Some(42)),
            }],
            Type::Int,
        );
        let errors = verify_module(&module).expect_err("undefined return must fail");
        assert!(errors.iter().any(|e| e.code == "HRT3008"));
    }
    #[test]
    fn rejects_non_boolean_branch_condition() {
        let module = function(
            vec![
                BasicBlock {
                    id: BlockId(0),
                    instructions: vec![Instruction::Constant {
                        result: 0,
                        ty: Type::Int,
                    }],
                    terminator: Terminator::Branch {
                        condition: 0,
                        then_block: BlockId(1),
                        else_block: BlockId(1),
                    },
                },
                BasicBlock {
                    id: BlockId(1),
                    instructions: vec![],
                    terminator: Terminator::Return(None),
                },
            ],
            Type::None,
        );
        let errors = verify_module(&module).expect_err("int branch condition must fail");
        assert!(errors.iter().any(|e| e.code == "HRT3007"));
    }
}

#[cfg(test)]
mod additional_verifier_tests {
    use super::*;

    #[test]
    fn rejects_store_with_wrong_local_type() {
        let module = Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![],
                returns: Type::None,
                locals: vec![Local {
                    id: LocalId(0),
                    name: "count".into(),
                    ty: Type::Int,
                    parameter_index: None,
                }],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::Literal {
                            result: 0,
                            value: LiteralValue::Bool(true),
                            ty: Type::Bool,
                        },
                        Instruction::StoreLocal {
                            local: LocalId(0),
                            value: 0,
                        },
                    ],
                    terminator: Terminator::Return(None),
                }],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("bool cannot be stored in int local");
        assert!(errors.iter().any(|error| error.code == "HRT3017"));
    }

    #[test]
    fn rejects_call_with_incompatible_argument_type() {
        let callee = Function {
            name: "identity".into(),
            parameters: vec![Type::Int],
            returns: Type::Int,
            locals: vec![Local {
                id: LocalId(0),
                name: "value".into(),
                ty: Type::Int,
                parameter_index: Some(0),
            }],
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![Instruction::LoadLocal {
                    result: 0,
                    local: LocalId(0),
                    ty: Type::Int,
                }],
                terminator: Terminator::Return(Some(0)),
            }],
            entry: BlockId(0),
        };
        let main_function = Function {
            name: "main".into(),
            parameters: vec![],
            returns: Type::Int,
            locals: vec![],
            blocks: vec![BasicBlock {
                id: BlockId(0),
                instructions: vec![
                    Instruction::Literal {
                        result: 0,
                        value: LiteralValue::Bool(true),
                        ty: Type::Bool,
                    },
                    Instruction::Call {
                        result: Some(1),
                        function: "identity".into(),
                        arguments: vec![0],
                        returns: Type::Int,
                    },
                ],
                terminator: Terminator::Return(Some(1)),
            }],
            entry: BlockId(0),
        };
        let errors = verify_module(&Module {
            functions: vec![callee, main_function],
        })
        .expect_err("call argument type mismatch must fail");
        assert!(errors.iter().any(|error| error.code == "HRT3021"));
    }

    #[test]
    fn rejects_binary_result_type_mismatch() {
        let module = Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![],
                returns: Type::Bool,
                locals: vec![],
                blocks: vec![BasicBlock {
                    id: BlockId(0),
                    instructions: vec![
                        Instruction::Literal {
                            result: 0,
                            value: LiteralValue::Int(1),
                            ty: Type::Int,
                        },
                        Instruction::Literal {
                            result: 1,
                            value: LiteralValue::Int(2),
                            ty: Type::Int,
                        },
                        Instruction::Binary {
                            result: 2,
                            op: BinaryOperator::Add,
                            ty: Type::Bool,
                            left: 0,
                            right: 1,
                        },
                    ],
                    terminator: Terminator::Return(Some(2)),
                }],
                entry: BlockId(0),
            }],
        };
        let errors = verify_module(&module).expect_err("binary result type must be int");
        assert!(errors.iter().any(|error| error.code == "HRT3018"));
    }
}

#[cfg(test)]
mod control_flow_verifier_tests {
    use super::*;

    fn module(blocks: Vec<BasicBlock>) -> Module {
        Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![],
                returns: Type::None,
                locals: vec![],
                blocks,
                entry: BlockId(0),
            }],
        }
    }

    #[test]
    fn rejects_duplicate_ssa_ids_across_blocks() {
        let module = module(vec![
            BasicBlock {
                id: BlockId(0),
                instructions: vec![Instruction::Literal {
                    result: 0,
                    value: LiteralValue::Int(1),
                    ty: Type::Int,
                }],
                terminator: Terminator::Jump(BlockId(1)),
            },
            BasicBlock {
                id: BlockId(1),
                instructions: vec![Instruction::Literal {
                    result: 0,
                    value: LiteralValue::Int(2),
                    ty: Type::Int,
                }],
                terminator: Terminator::Return(None),
            },
        ]);
        let errors = verify_module(&module).expect_err("SSA identifiers are function-unique");
        assert!(errors.iter().any(|error| error.code == "HRT3024"));
    }

    #[test]
    fn rejects_branch_targets_that_do_not_exist() {
        let module = module(vec![BasicBlock {
            id: BlockId(0),
            instructions: vec![Instruction::Literal {
                result: 0,
                value: LiteralValue::Bool(true),
                ty: Type::Bool,
            }],
            terminator: Terminator::Jump(BlockId(99)),
        }]);
        let errors = verify_module(&module).expect_err("branch targets must exist");
        assert!(errors.iter().any(|error| error.code == "HRT3010"));
    }

    #[test]
    fn rejects_blocks_that_are_not_reachable_from_entry() {
        let module = module(vec![
            BasicBlock {
                id: BlockId(0),
                instructions: vec![],
                terminator: Terminator::Return(None),
            },
            BasicBlock {
                id: BlockId(1),
                instructions: vec![],
                terminator: Terminator::Return(None),
            },
        ]);
        let errors = verify_module(&module).expect_err("orphan blocks are invalid MIR");
        assert!(errors.iter().any(|error| error.code == "HRT3025"));
    }

    #[test]
    fn accepts_a_loop_back_edge_and_reachable_exit() {
        let module = module(vec![
            BasicBlock {
                id: BlockId(0),
                instructions: vec![Instruction::Literal {
                    result: 0,
                    value: LiteralValue::Bool(true),
                    ty: Type::Bool,
                }],
                terminator: Terminator::Branch {
                    condition: 0,
                    then_block: BlockId(1),
                    else_block: BlockId(2),
                },
            },
            BasicBlock {
                id: BlockId(1),
                instructions: vec![],
                terminator: Terminator::Jump(BlockId(0)),
            },
            BasicBlock {
                id: BlockId(2),
                instructions: vec![],
                terminator: Terminator::Return(None),
            },
        ]);
        assert!(verify_module(&module).is_ok());
    }
}
