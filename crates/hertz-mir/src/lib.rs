//! Backend-independent control-flow MIR and structural verifier.
use hertz_diagnostics::Diagnostic;
use hertz_types::Type;
use std::collections::{BTreeMap, BTreeSet};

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
    pub blocks: Vec<BasicBlock>,
    pub entry: BlockId,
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
    Binary {
        result: u32,
        ty: Type,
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

/// Check unique identities, entry/target validity, SSA value definitions and terminator operands.
///
/// # Errors
/// Returns one or more verifier diagnostics when the module violates MIR invariants.
pub fn verify_module(module: &Module) -> Result<(), Vec<Diagnostic>> {
    let mut errors = Vec::new();
    let function_names: BTreeSet<_> = module.functions.iter().map(|f| f.name.as_str()).collect();
    if function_names.len() != module.functions.len() {
        errors.push(Diagnostic::error(
            "HRT3001",
            "duplicate function name in MIR module",
        ));
    }
    for function in &module.functions {
        verify_function(function, &function_names, &mut errors);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[allow(clippy::too_many_lines)]
fn verify_function(function: &Function, functions: &BTreeSet<&str>, errors: &mut Vec<Diagnostic>) {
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
    for block in &function.blocks {
        let mut values = BTreeMap::<u32, Type>::new();
        for instruction in &block.instructions {
            let (result, ty) = match instruction {
                Instruction::Constant { result, ty } | Instruction::Binary { result, ty, .. } => {
                    (Some(*result), Some(ty))
                }
                Instruction::Call {
                    result, returns, ..
                } => (*result, Some(returns)),
            };
            if let (Some(id), Some(ty)) = (result, ty)
                && values.insert(id, ty.clone()).is_some()
            {
                errors.push(Diagnostic::error(
                    "HRT3004",
                    format!(
                        "function '{}', block {}: duplicate SSA value %{}",
                        function.name, block.id.0, id
                    ),
                ));
            }
            match instruction {
                Instruction::Binary { left, right, .. } => {
                    for operand in [left, right] {
                        if !values.contains_key(operand) {
                            errors.push(Diagnostic::error(
                                "HRT3005",
                                format!(
                                    "function '{}', block {}: use of undefined value %{}",
                                    function.name, block.id.0, operand
                                ),
                            ));
                        }
                    }
                }
                Instruction::Call {
                    function: callee,
                    arguments,
                    ..
                } => {
                    if !functions.contains(callee.as_str()) {
                        errors.push(Diagnostic::error(
                            "HRT3006",
                            format!(
                                "function '{}': call to unknown function '{callee}'",
                                function.name
                            ),
                        ));
                    }
                    for operand in arguments {
                        if !values.contains_key(operand) {
                            errors.push(Diagnostic::error(
                                "HRT3005",
                                format!(
                                    "function '{}', block {}: use of undefined value %{}",
                                    function.name, block.id.0, operand
                                ),
                            ));
                        }
                    }
                }
                Instruction::Constant { .. } => {}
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
                match (value, &function.returns) { (None, Type::None) => {}, (Some(id), expected) if values.contains_key(id) && values.get(id) == Some(expected) => {}, (Some(id), _) => errors.push(Diagnostic::error("HRT3008", format!("function '{}', block {}: return value %{} is missing or has the wrong type", function.name, block.id.0, id))), (None, _) => errors.push(Diagnostic::error("HRT3009", format!("function '{}', block {}: missing return value", function.name, block.id.0))), }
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

#[cfg(test)]
mod tests {
    use super::*;
    fn function(blocks: Vec<BasicBlock>, returns: Type) -> Module {
        Module {
            functions: vec![Function {
                name: "main".into(),
                parameters: vec![],
                returns,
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
