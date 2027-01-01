//! Cranelift native object backend for verified Hertz MIR.
//!
//! All native code generation enters through the typed MIR verifier. The
//! backend rejects unsupported MIR instructions; it never routes through C,
//! `CPython` or another interpreter as a fallback.

use std::{collections::BTreeMap, path::Path};

use cranelift_codegen::{
    ir::{
        AbiParam, InstBuilder, TrapCode, UserFuncName,
        condcodes::{FloatCC, IntCC},
        types,
    },
    settings,
    settings::Configurable,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use hertz_mir::{
    BlockId, Function as MirFunction, Instruction, LiteralValue, LocalId, Module as MirModule,
    Terminator, lower_module, verify_module,
};
use hertz_semantic::{Module as HertzModule, check_module, lower_source};
use hertz_types::Type;

#[derive(Debug)]
pub enum CodegenError {
    Backend(String),
    Unsupported(String),
    Semantic(String),
    Io(std::io::Error),
}

impl std::fmt::Display for CodegenError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Backend(message) | Self::Unsupported(message) | Self::Semantic(message) => {
                formatter.write_str(message)
            }
            Self::Io(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for CodegenError {}

impl From<std::io::Error> for CodegenError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

fn clif_type(ty: &Type) -> Result<cranelift_codegen::ir::Type, CodegenError> {
    match ty {
        Type::Int => Ok(types::I64),
        Type::Float => Ok(types::F64),
        Type::Bool => Ok(types::I8),
        Type::Any => Err(CodegenError::Unsupported(
            "dynamic Any values are not yet supported by the native ABI".into(),
        )),
        Type::Borrow(_) | Type::MutableBorrow(_) => Err(CodegenError::Unsupported(
            "borrowed parameters are type-checked but are not yet supported by the native ownership ABI".into(),
        )),
        Type::None => Err(CodegenError::Unsupported(
            "None is not a value-bearing Cranelift ABI type".into(),
        )),
        Type::Object => Err(CodegenError::Unsupported(
            "object values require a native object ABI, which is not implemented".into(),
        )),
        other => Err(CodegenError::Unsupported(format!(
            "Cranelift backend does not yet lower {other}"
        ))),
    }
}

fn mir_signature(
    object: &ObjectModule,
    function: &MirFunction,
) -> Result<cranelift_codegen::ir::Signature, CodegenError> {
    let mut signature = object.make_signature();
    for parameter in &function.parameters {
        signature.params.push(AbiParam::new(clif_type(parameter)?));
    }
    if function.returns != Type::None {
        signature
            .returns
            .push(AbiParam::new(clif_type(&function.returns)?));
    }
    Ok(signature)
}

fn format_semantic_errors(
    diagnostics: impl IntoIterator<Item = hertz_semantic::Diagnostic>,
) -> String {
    diagnostics
        .into_iter()
        .map(|diagnostic| format!("{}: {}", diagnostic.function, diagnostic.message))
        .collect::<Vec<_>>()
        .join("\n")
}

fn preflight_native_abi(module: &HertzModule) -> Result<(), CodegenError> {
    fn inspect(expression: &hertz_semantic::Expression) -> Result<(), CodegenError> {
        use hertz_semantic::Expression;
        match expression {
            Expression::Dereference(_) => Err(CodegenError::Unsupported(
                "dereference requires an ownership-aware native ABI, which is not implemented"
                    .into(),
            )),
            Expression::Binary { left, right, .. } | Expression::Compare { left, right, .. } => {
                inspect(left)?;
                inspect(right)
            }
            Expression::Unary { value, .. } => inspect(value),
            Expression::Boolean { values, .. }
            | Expression::Call {
                arguments: values, ..
            } => {
                for value in values {
                    inspect(value)?;
                }
                Ok(())
            }
            Expression::Borrow { .. }
            | Expression::None
            | Expression::Bool(_)
            | Expression::Int(_)
            | Expression::Float(_)
            | Expression::Str(_)
            | Expression::Name(_) => Ok(()),
        }
    }

    fn inspect_statements(statements: &[hertz_semantic::Statement]) -> Result<(), CodegenError> {
        for statement in statements {
            match statement {
                hertz_semantic::Statement::Let { value, .. }
                | hertz_semantic::Statement::Assign { value, .. }
                | hertz_semantic::Statement::Expression(value) => inspect(value)?,
                hertz_semantic::Statement::Return(value) => {
                    if let Some(value) = value {
                        inspect(value)?;
                    }
                }
                hertz_semantic::Statement::If {
                    condition,
                    then_body,
                    else_body,
                } => {
                    inspect(condition)?;
                    inspect_statements(then_body)?;
                    inspect_statements(else_body)?;
                }
                hertz_semantic::Statement::While { condition, body } => {
                    inspect(condition)?;
                    inspect_statements(body)?;
                }
                hertz_semantic::Statement::Pass => {}
            }
        }
        Ok(())
    }

    for function in &module.functions {
        for parameter in &function.parameters {
            if matches!(parameter.ty, Type::Borrow(_) | Type::MutableBorrow(_)) {
                return Err(CodegenError::Unsupported(
                    "borrowed parameters require caller-to-callee loan propagation in the native ownership ABI"
                        .into(),
                ));
            }
            let _ = clif_type(&parameter.ty)?;
        }
        let _ = clif_type(&function.returns).or_else(|error| {
            if function.returns == Type::None {
                Ok(types::I8)
            } else {
                Err(error)
            }
        })?;
        inspect_statements(&function.body)?;
    }
    Ok(())
}

fn checked_mir(module: &HertzModule) -> Result<MirModule, CodegenError> {
    preflight_native_abi(module)?;
    let checked = check_module(module)
        .map_err(|diagnostics| CodegenError::Semantic(format_semantic_errors(diagnostics)))?;
    let mir = lower_module(module, &checked).map_err(|diagnostics| {
        CodegenError::Semantic(
            diagnostics
                .into_iter()
                .map(|diagnostic| format!("{diagnostic:?}"))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })?;
    verify_module(&mir).map_err(|diagnostics| {
        CodegenError::Semantic(
            diagnostics
                .into_iter()
                .map(|diagnostic| format!("{diagnostic:?}"))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })?;
    Ok(mir)
}

/// Generate a native object file from a semantic Hertz module.
///
/// Semantic analysis, semantic-IR-to-MIR lowering and MIR verification are
/// mandatory gates before Cranelift is invoked.
///
/// # Errors
/// Returns an error if semantic checking, MIR lowering/verification, native
/// code generation, object emission or filesystem output fails.
pub fn emit_object(module: &HertzModule, output: &Path) -> Result<(), CodegenError> {
    let mir = checked_mir(module)?;
    emit_mir_object(&mir, output)
}

/// Parse, lower, type-check, verify and emit a native object from Hertz source.
///
/// # Errors
/// Returns syntax, semantic, MIR, backend or filesystem diagnostics.
pub fn compile_source_to_object(source: &str, output: &Path) -> Result<(), CodegenError> {
    let module = lower_source(source)
        .map_err(|diagnostics| CodegenError::Semantic(format_semantic_errors(diagnostics)))?;
    let entry = module
        .functions
        .iter()
        .find(|function| function.name == "main")
        .ok_or_else(|| {
            CodegenError::Semantic("executable source must define main() -> int".into())
        })?;
    if !entry.parameters.is_empty() || entry.returns != Type::Int {
        return Err(CodegenError::Semantic(
            "native executable entrypoint must have signature main() -> int".into(),
        ));
    }
    let mir = checked_mir(&module)?;
    emit_mir_object(&mir, output)
}

#[allow(clippy::too_many_lines)]
fn emit_mir_object(mir: &MirModule, output: &Path) -> Result<(), CodegenError> {
    verify_module(mir).map_err(|diagnostics| {
        CodegenError::Semantic(
            diagnostics
                .into_iter()
                .map(|diagnostic| format!("{diagnostic:?}"))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })?;

    let mut flag_builder = settings::builder();
    flag_builder
        .set("is_pic", "true")
        .map_err(|error| CodegenError::Backend(format!("{error:?}")))?;
    let isa_builder =
        cranelift_native::builder().map_err(|error| CodegenError::Backend(error.to_owned()))?;
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .map_err(|error| CodegenError::Backend(format!("{error:?}")))?;
    let object_builder = ObjectBuilder::new(isa, "hz-module", default_libcall_names())
        .map_err(|error| CodegenError::Backend(format!("{error:?}")))?;
    let mut object = ObjectModule::new(object_builder);

    let mut function_ids = BTreeMap::<String, FuncId>::new();
    for function in &mir.functions {
        let signature = mir_signature(&object, function)?;
        let id = object
            .declare_function(&function.name, Linkage::Export, &signature)
            .map_err(|error| CodegenError::Backend(format!("{error:?}")))?;
        function_ids.insert(function.name.clone(), id);
    }

    let mut context = object.make_context();
    let mut builder_context = FunctionBuilderContext::new();
    for function in &mir.functions {
        let function_id = function_ids[&function.name];
        context.func.signature = mir_signature(&object, function)?;
        context.func.name = UserFuncName::user(0, function_id.as_u32());

        {
            let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
            let mut block_ids = BTreeMap::<BlockId, cranelift_codegen::ir::Block>::new();
            for block in &function.blocks {
                block_ids.insert(block.id, builder.create_block());
            }
            let entry = *block_ids.get(&function.entry).ok_or_else(|| {
                CodegenError::Unsupported(format!(
                    "function '{}' has no Cranelift entry block",
                    function.name
                ))
            })?;
            builder.append_block_params_for_function_params(entry);
            builder.switch_to_block(entry);
            let entry_parameters = builder.block_params(entry).to_vec();

            let mut variables = BTreeMap::<LocalId, Variable>::new();
            for local in &function.locals {
                let variable = builder.declare_var(clif_type(&local.ty)?);
                variables.insert(local.id, variable);
            }
            for local in &function.locals {
                if let Some(parameter_index) = local.parameter_index {
                    let parameter = entry_parameters
                        .get(parameter_index as usize)
                        .copied()
                        .ok_or_else(|| {
                            CodegenError::Unsupported(format!(
                                "function '{}': parameter local '{}' has invalid index",
                                function.name, local.name
                            ))
                        })?;
                    builder.def_var(variables[&local.id], parameter);
                }
            }

            let mut values = BTreeMap::<u32, (cranelift_codegen::ir::Value, Type)>::new();
            for block in &function.blocks {
                builder.switch_to_block(block_ids[&block.id]);
                for instruction in &block.instructions {
                    emit_mir_instruction(
                        instruction,
                        &mut builder,
                        &variables,
                        &mut values,
                        &function_ids,
                        &mut object,
                        &function.name,
                    )?;
                }
                match &block.terminator {
                    Terminator::Return(Some(value)) => {
                        let value = lookup_value(&values, *value, &function.name)?;
                        builder.ins().return_(&[value.0]);
                    }
                    Terminator::Return(None) => {
                        builder.ins().return_(&[]);
                    }
                    Terminator::Jump(target) => {
                        let target = block_ids.get(target).copied().ok_or_else(|| {
                            CodegenError::Unsupported(format!(
                                "function '{}': missing MIR jump target {}",
                                function.name, target.0
                            ))
                        })?;
                        builder.ins().jump(target, &[]);
                    }
                    Terminator::Branch {
                        condition,
                        then_block,
                        else_block,
                    } => {
                        let condition = lookup_value(&values, *condition, &function.name)?;
                        if condition.1 != Type::Bool {
                            return Err(CodegenError::Unsupported(format!(
                                "function '{}': MIR branch condition is not bool",
                                function.name
                            )));
                        }
                        let condition = builder.ins().icmp_imm_s(IntCC::NotEqual, condition.0, 0);
                        let then_block = block_ids.get(then_block).copied().ok_or_else(|| {
                            CodegenError::Unsupported(format!(
                                "function '{}': missing then target",
                                function.name
                            ))
                        })?;
                        let else_block = block_ids.get(else_block).copied().ok_or_else(|| {
                            CodegenError::Unsupported(format!(
                                "function '{}': missing else target",
                                function.name
                            ))
                        })?;
                        builder
                            .ins()
                            .brif(condition, then_block, &[], else_block, &[]);
                    }
                    Terminator::Unreachable => {
                        builder.ins().trap(TrapCode::unwrap_user(1));
                    }
                }
            }
            builder.seal_all_blocks();
            builder.finalize(object.target_config());
        }

        object
            .define_function(function_id, &mut context)
            .map_err(|error| CodegenError::Backend(format!("{error:?}")))?;
        object.clear_context(&mut context);
    }

    #[cfg(target_os = "windows")]
    if function_ids.contains_key("main") {
        emit_windows_entrypoint(&mut object, &function_ids)?;
    }

    let product = object.finish();
    let bytes = product
        .emit()
        .map_err(|error| CodegenError::Backend(format!("{error:?}")))?;
    std::fs::write(output, bytes)?;
    Ok(())
}

fn define_value(
    values: &mut BTreeMap<u32, (cranelift_codegen::ir::Value, Type)>,
    id: u32,
    value: cranelift_codegen::ir::Value,
    ty: Type,
    function_name: &str,
) -> Result<(), CodegenError> {
    if values.insert(id, (value, ty)).is_some() {
        Err(CodegenError::Unsupported(format!(
            "function '{function_name}': duplicate MIR value %{id}"
        )))
    } else {
        Ok(())
    }
}

fn lookup_value(
    values: &BTreeMap<u32, (cranelift_codegen::ir::Value, Type)>,
    id: u32,
    function: &str,
) -> Result<(cranelift_codegen::ir::Value, Type), CodegenError> {
    values.get(&id).cloned().ok_or_else(|| {
        CodegenError::Unsupported(format!(
            "function '{function}': MIR value %{id} is unavailable to Cranelift"
        ))
    })
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_lines)]
fn emit_mir_instruction(
    instruction: &Instruction,
    builder: &mut FunctionBuilder<'_>,
    variables: &BTreeMap<LocalId, Variable>,
    values: &mut BTreeMap<u32, (cranelift_codegen::ir::Value, Type)>,
    functions: &BTreeMap<String, FuncId>,
    object: &mut ObjectModule,
    function_name: &str,
) -> Result<(), CodegenError> {
    match instruction {
        Instruction::Constant { .. } => Err(CodegenError::Unsupported(
            "uninitialized MIR Constant instruction cannot be emitted".into(),
        )),
        Instruction::Literal { result, value, ty } => {
            let value = match value {
                LiteralValue::None => builder.ins().iconst(types::I8, 0),
                LiteralValue::Bool(value) => builder.ins().iconst(types::I8, i64::from(*value)),
                LiteralValue::Int(value) => builder.ins().iconst(types::I64, *value),
                LiteralValue::Float(bits) => builder.ins().f64const(f64::from_bits(*bits)),
                LiteralValue::Str(_) => {
                    return Err(CodegenError::Unsupported(
                        "string literal code generation is not implemented".into(),
                    ));
                }
            };
            define_value(values, *result, value, ty.clone(), function_name)
        }
        Instruction::LoadLocal {
            result, local, ty, ..
        } => {
            let variable = variables.get(local).copied().ok_or_else(|| {
                CodegenError::Unsupported(format!(
                    "function '{function_name}': unknown MIR local {}",
                    local.0
                ))
            })?;
            let value = builder.use_var(variable);
            define_value(values, *result, value, ty.clone(), function_name)
        }
        Instruction::BorrowLocal { .. }
        | Instruction::ReferenceRead { .. }
        | Instruction::DereferenceReference { .. }
        | Instruction::CreateReference { .. }
        | Instruction::EndBorrow { .. }
        | Instruction::UnbindReference { .. }
        | Instruction::CopyReference { .. }
        | Instruction::MoveReference { .. }
        | Instruction::MutatePlace { .. } | Instruction::ReadPlace { .. }
        | Instruction::MovePlace { .. } | Instruction::StorePlace { .. }
        | Instruction::DropLocal { .. } | Instruction::DropPlace { .. }
        | Instruction::BorrowUse { .. } => Err(CodegenError::Unsupported(
            "ownership loan MIR requires the ownership-aware native ABI, which is not enabled for this backend subset".into(),
        )),
        Instruction::StoreLocal { local, value } => {
            let variable = variables.get(local).copied().ok_or_else(|| {
                CodegenError::Unsupported(format!(
                    "function '{function_name}': unknown MIR local {}",
                    local.0
                ))
            })?;
            let value = lookup_value(values, *value, function_name)?;
            builder.def_var(variable, value.0);
            Ok(())
        }
        Instruction::Binary {
            result,
            op,
            ty,
            left,
            right,
        } => {
            let left = lookup_value(values, *left, function_name)?;
            let right = lookup_value(values, *right, function_name)?;
            let value = match (&left.1, &right.1, ty, op) {
                (Type::Int, Type::Int, Type::Int, hertz_semantic::BinaryOperator::Add) => {
                    builder.ins().iadd(left.0, right.0)
                }
                (Type::Int, Type::Int, Type::Int, hertz_semantic::BinaryOperator::Subtract) => {
                    builder.ins().isub(left.0, right.0)
                }
                (Type::Int, Type::Int, Type::Int, hertz_semantic::BinaryOperator::Multiply) => {
                    builder.ins().imul(left.0, right.0)
                }
                (Type::Float, Type::Float, Type::Float, hertz_semantic::BinaryOperator::Add) => {
                    builder.ins().fadd(left.0, right.0)
                }
                (
                    Type::Float,
                    Type::Float,
                    Type::Float,
                    hertz_semantic::BinaryOperator::Subtract,
                ) => builder.ins().fsub(left.0, right.0),
                (
                    Type::Float,
                    Type::Float,
                    Type::Float,
                    hertz_semantic::BinaryOperator::Multiply,
                ) => builder.ins().fmul(left.0, right.0),
                (Type::Float, Type::Float, Type::Float, hertz_semantic::BinaryOperator::Divide) => {
                    builder.ins().fdiv(left.0, right.0)
                }
                _ => {
                    return Err(CodegenError::Unsupported(format!(
                        "Cranelift binary operation {op:?} does not support operand/result types {} and {} -> {ty}",
                        left.1, right.1
                    )));
                }
            };
            define_value(values, *result, value, ty.clone(), function_name)
        }
        Instruction::Unary {
            result,
            op,
            ty,
            value,
        } => {
            let operand = lookup_value(values, *value, function_name)?;
            let value = match op {
                hertz_semantic::UnaryOperator::Positive => operand.0,
                hertz_semantic::UnaryOperator::Negative if operand.1 == Type::Int => {
                    builder.ins().ineg(operand.0)
                }
                hertz_semantic::UnaryOperator::Negative if operand.1 == Type::Float => {
                    builder.ins().fneg(operand.0)
                }
                hertz_semantic::UnaryOperator::Not if operand.1 == Type::Bool => {
                    let condition = builder.ins().icmp_imm_s(IntCC::Equal, operand.0, 0);
                    let yes = builder.ins().iconst(types::I8, 1);
                    let no = builder.ins().iconst(types::I8, 0);
                    builder.ins().select(condition, yes, no)
                }
                _ => {
                    return Err(CodegenError::Unsupported(format!(
                        "unary operator {op:?} is not yet lowered for {}",
                        operand.1
                    )));
                }
            };
            define_value(values, *result, value, ty.clone(), function_name)
        }
        Instruction::Compare {
            result,
            op,
            left,
            right,
        } => {
            let left = lookup_value(values, *left, function_name)?;
            let right = lookup_value(values, *right, function_name)?;
            if left.1 != right.1 || !matches!(left.1, Type::Int | Type::Bool | Type::Float) {
                return Err(CodegenError::Unsupported(format!(
                    "comparison code generation does not support {} and {}",
                    left.1, right.1
                )));
            }
            let condition = if left.1 == Type::Float {
                let condition_code = match op {
                    hertz_semantic::Comparison::Equal => FloatCC::Equal,
                    hertz_semantic::Comparison::NotEqual => FloatCC::NotEqual,
                    hertz_semantic::Comparison::Less => FloatCC::LessThan,
                    hertz_semantic::Comparison::LessEqual => FloatCC::LessThanOrEqual,
                    hertz_semantic::Comparison::Greater => FloatCC::GreaterThan,
                    hertz_semantic::Comparison::GreaterEqual => FloatCC::GreaterThanOrEqual,
                };
                builder.ins().fcmp(condition_code, left.0, right.0)
            } else {
                let condition_code = match op {
                    hertz_semantic::Comparison::Equal => IntCC::Equal,
                    hertz_semantic::Comparison::NotEqual => IntCC::NotEqual,
                    hertz_semantic::Comparison::Less => IntCC::SignedLessThan,
                    hertz_semantic::Comparison::LessEqual => IntCC::SignedLessThanOrEqual,
                    hertz_semantic::Comparison::Greater => IntCC::SignedGreaterThan,
                    hertz_semantic::Comparison::GreaterEqual => IntCC::SignedGreaterThanOrEqual,
                };
                builder.ins().icmp(condition_code, left.0, right.0)
            };
            let yes = builder.ins().iconst(types::I8, 1);
            let no = builder.ins().iconst(types::I8, 0);
            let value = builder.ins().select(condition, yes, no);
            define_value(values, *result, value, Type::Bool, function_name)
        }
        Instruction::Call {
            result,
            function,
            arguments,
            returns,
        } => {
            let function_id = functions.get(function).copied().ok_or_else(|| {
                CodegenError::Unsupported(format!(
                    "call to builtin or unknown function '{function}' is not yet lowered"
                ))
            })?;
            let arguments = arguments
                .iter()
                .map(|id| lookup_value(values, *id, function_name).map(|value| value.0))
                .collect::<Result<Vec<_>, _>>()?;
            let function_ref = object.declare_func_in_func(function_id, builder.func);
            let call = builder.ins().call(function_ref, &arguments);
            if let Some(result) = result {
                let value = builder.inst_results(call).first().copied().ok_or_else(|| {
                    CodegenError::Unsupported(format!(
                        "call to '{function}' did not produce a Cranelift result"
                    ))
                })?;
                define_value(values, *result, value, returns.clone(), function_name)
            } else {
                Ok(())
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn emit_windows_entrypoint(
    object: &mut ObjectModule,
    functions: &BTreeMap<String, FuncId>,
) -> Result<(), CodegenError> {
    let main_id = *functions.get("main").ok_or_else(|| {
        CodegenError::Unsupported("Windows executable requires main() -> int".into())
    })?;
    let mut exit_signature = object.make_signature();
    exit_signature.params.push(AbiParam::new(types::I32));
    let exit_id = object
        .declare_function("ExitProcess", Linkage::Import, &exit_signature)
        .map_err(|error| CodegenError::Backend(format!("{error:?}")))?;

    let entry_signature = object.make_signature();
    let entry_id = object
        .declare_function("mainCRTStartup", Linkage::Export, &entry_signature)
        .map_err(|error| CodegenError::Backend(format!("{error:?}")))?;
    let mut context = object.make_context();
    context.func.signature = entry_signature;
    context.func.name = UserFuncName::user(0, entry_id.as_u32());
    let mut builder_context = FunctionBuilderContext::new();
    {
        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let entry = builder.create_block();
        builder.switch_to_block(entry);
        builder.seal_block(entry);
        let main_ref = object.declare_func_in_func(main_id, builder.func);
        let main_call = builder.ins().call(main_ref, &[]);
        let main_result = builder
            .inst_results(main_call)
            .first()
            .copied()
            .ok_or_else(|| {
                CodegenError::Unsupported("main() -> int did not produce an exit value".into())
            })?;
        let exit_code = builder.ins().ireduce(types::I32, main_result);
        let exit_ref = object.declare_func_in_func(exit_id, builder.func);
        builder.ins().call(exit_ref, &[exit_code]);
        builder.ins().return_(&[]);
        builder.seal_all_blocks();
        builder.finalize(object.target_config());
    }
    object
        .define_function(entry_id, &mut context)
        .map_err(|error| CodegenError::Backend(format!("{error:?}")))?;
    object.clear_context(&mut context);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::{compile_source_to_object, emit_object};
    use hertz_semantic::{
        BinaryOperator, Comparison, Expression, Function, Module, Parameter, Statement,
    };
    use hertz_types::Type;
    use object::{Object, ObjectSymbol};

    #[test]
    fn rejects_any_until_dynamic_native_abi_exists() {
        let module = Module {
            functions: vec![
                Function {
                    name: "identity".into(),
                    parameters: vec![Parameter {
                        name: "value".into(),
                        ty: Type::Any,
                    }],
                    returns: Type::Any,
                    body: vec![Statement::Return(Some(Expression::Name("value".into())))],
                },
                Function {
                    name: "main".into(),
                    parameters: vec![],
                    returns: Type::Int,
                    body: vec![Statement::Return(Some(Expression::Int(0)))],
                },
            ],
        };
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("any.o");
        let error = emit_object(&module, &output).expect_err("Any must not be silently lowered");
        assert!(error.to_string().contains("dynamic Any values"));
    }

    #[test]
    fn rejects_borrowed_parameters_until_ownership_abi_exists() {
        let source = "def inspect(value: Borrow[str]) -> None:\n    pass\ndef main() -> int:\n    return 0\n";
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("borrow.o");
        let error = compile_source_to_object(source, &output)
            .expect_err("borrowed parameter must not be lowered without an ABI");
        assert!(
            error
                .to_string()
                .contains("caller-to-callee loan propagation")
        );
        assert!(
            !output.exists(),
            "unsupported ownership ABI must emit no object"
        );
    }

    #[test]
    fn rejects_dereference_until_ownership_native_abi_exists() {
        let source = "def main() -> int:\n    owner: int = 42\n    view: Borrow[int] = borrow(owner)\n    return deref(view)\n";
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("deref.o");
        let error = compile_source_to_object(source, &output)
            .expect_err("dereference must not be emitted without native ownership ABI");
        assert!(error.to_string().contains("ownership-aware native ABI"));
        assert!(
            !output.exists(),
            "unsupported ownership MIR must emit no object"
        );
    }

    #[test]
    fn rejects_object_until_native_object_abi_exists() {
        let module = Module {
            functions: vec![
                Function {
                    name: "identity".into(),
                    parameters: vec![Parameter {
                        name: "value".into(),
                        ty: Type::Object,
                    }],
                    returns: Type::Object,
                    body: vec![Statement::Return(Some(Expression::Name("value".into())))],
                },
                Function {
                    name: "main".into(),
                    parameters: vec![],
                    returns: Type::Int,
                    body: vec![Statement::Return(Some(Expression::Int(0)))],
                },
            ],
        };
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("object.o");
        let error = emit_object(&module, &output).expect_err("object must not be silently lowered");
        assert!(error.to_string().contains("object"));
    }

    #[test]
    fn emits_native_object_for_typed_integer_function() {
        let module = Module {
            functions: vec![Function {
                name: "hertz_add".into(),
                parameters: vec![
                    Parameter {
                        name: "left".into(),
                        ty: Type::Int,
                    },
                    Parameter {
                        name: "right".into(),
                        ty: Type::Int,
                    },
                ],
                returns: Type::Int,
                body: vec![Statement::Return(Some(Expression::Binary {
                    op: BinaryOperator::Add,
                    left: Box::new(Expression::Name("left".into())),
                    right: Box::new(Expression::Name("right".into())),
                }))],
            }],
        };
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("module.o");
        emit_object(&module, &output).expect("object generation");
        let bytes = std::fs::read(output).expect("object bytes");
        let object = object::File::parse(bytes.as_slice()).expect("valid native object file");
        assert_eq!(object.architecture(), object::Architecture::X86_64);
        assert!(bytes.len() > 128);
    }

    #[test]
    fn lowers_local_variables_assignments_and_direct_calls() {
        let add = Function {
            name: "hertz_add".into(),
            parameters: vec![
                Parameter {
                    name: "left".into(),
                    ty: Type::Int,
                },
                Parameter {
                    name: "right".into(),
                    ty: Type::Int,
                },
            ],
            returns: Type::Int,
            body: vec![Statement::Return(Some(Expression::Binary {
                op: BinaryOperator::Add,
                left: Box::new(Expression::Name("left".into())),
                right: Box::new(Expression::Name("right".into())),
            }))],
        };
        let main = Function {
            name: "hertz_compute".into(),
            parameters: vec![],
            returns: Type::Int,
            body: vec![
                Statement::Let {
                    name: "answer".into(),
                    annotation: Type::Int,
                    value: Expression::Call {
                        function: "hertz_add".into(),
                        arguments: vec![Expression::Int(20), Expression::Int(20)],
                    },
                },
                Statement::Assign {
                    name: "answer".into(),
                    value: Expression::Binary {
                        op: BinaryOperator::Add,
                        left: Box::new(Expression::Name("answer".into())),
                        right: Box::new(Expression::Int(2)),
                    },
                },
                Statement::Return(Some(Expression::Name("answer".into()))),
            ],
        };
        let module = Module {
            functions: vec![add, main],
        };
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("module.o");
        emit_object(&module, &output).expect("object generation");
        let bytes = std::fs::read(output).expect("object bytes");
        let object = object::File::parse(bytes.as_slice()).expect("valid native object file");
        assert_eq!(object.architecture(), object::Architecture::X86_64);
        assert!(
            object
                .symbols()
                .any(|symbol| symbol.name() == Ok("hertz_compute"))
        );
    }

    #[test]
    fn compiles_python_syntax_source_to_native_object_without_python_or_c() {
        let source = "def add(a: int, b: int) -> int:\n    return a + b\n\ndef main() -> int:\n    answer: int = add(20, 22)\n    return answer\n";
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("program.o");
        compile_source_to_object(source, &output).expect("source to native object");
        let bytes = std::fs::read(output).expect("object bytes");
        let object = object::File::parse(bytes.as_slice()).expect("valid native object");
        assert!(object.symbols().any(|symbol| symbol.name() == Ok("main")));
    }

    #[test]
    fn lowers_comparisons_if_else_and_while_loops() {
        let choose = Function {
            name: "choose".into(),
            parameters: vec![Parameter {
                name: "value".into(),
                ty: Type::Int,
            }],
            returns: Type::Int,
            body: vec![
                Statement::Let {
                    name: "result".into(),
                    annotation: Type::Int,
                    value: Expression::Int(0),
                },
                Statement::If {
                    condition: Expression::Compare {
                        op: Comparison::Greater,
                        left: Box::new(Expression::Name("value".into())),
                        right: Box::new(Expression::Int(0)),
                    },
                    then_body: vec![Statement::Assign {
                        name: "result".into(),
                        value: Expression::Name("value".into()),
                    }],
                    else_body: vec![Statement::Assign {
                        name: "result".into(),
                        value: Expression::Int(1),
                    }],
                },
                Statement::Return(Some(Expression::Name("result".into()))),
            ],
        };
        let count = Function {
            name: "count".into(),
            parameters: vec![Parameter {
                name: "limit".into(),
                ty: Type::Int,
            }],
            returns: Type::Int,
            body: vec![
                Statement::Let {
                    name: "index".into(),
                    annotation: Type::Int,
                    value: Expression::Int(0),
                },
                Statement::While {
                    condition: Expression::Compare {
                        op: Comparison::Less,
                        left: Box::new(Expression::Name("index".into())),
                        right: Box::new(Expression::Name("limit".into())),
                    },
                    body: vec![Statement::Assign {
                        name: "index".into(),
                        value: Expression::Binary {
                            op: BinaryOperator::Add,
                            left: Box::new(Expression::Name("index".into())),
                            right: Box::new(Expression::Int(1)),
                        },
                    }],
                },
                Statement::Return(Some(Expression::Name("index".into()))),
            ],
        };
        let module = Module {
            functions: vec![choose, count],
        };
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("control.o");
        emit_object(&module, &output).expect("control-flow object generation");
        let bytes = std::fs::read(output).expect("object bytes");
        let object = object::File::parse(bytes.as_slice()).expect("valid native object");
        assert!(object.symbols().any(|symbol| symbol.name() == Ok("choose")));
        assert!(object.symbols().any(|symbol| symbol.name() == Ok("count")));
    }

    #[test]
    fn compiles_source_with_branch_and_loop_control_flow() {
        let source = "def main() -> int:\n    limit: int = 5\n    result: int = 0\n    if limit > 0:\n        result = limit\n    else:\n        result = 1\n    index: int = 0\n    while index < result:\n        index = index + 1\n    return index\n";
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("control.o");
        compile_source_to_object(source, &output).expect("control-flow source compilation");
        let bytes = std::fs::read(output).expect("object bytes");
        let object = object::File::parse(bytes.as_slice()).expect("valid native object");
        assert!(object.symbols().any(|symbol| symbol.name() == Ok("main")));
    }

    #[test]
    fn rejects_invalid_native_entrypoint_signature() {
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("bad-main.o");
        let no_main = "def helper() -> int:\n    return 42\n";
        let error = compile_source_to_object(no_main, &output).expect_err("main is required");
        assert!(error.to_string().contains("must define main() -> int"));

        let void_main = "def main() -> None:\n    return\n";
        let error = compile_source_to_object(void_main, &output).expect_err("main must return int");
        assert!(error.to_string().contains("main() -> int"));
    }

    #[test]
    fn compiles_float_literals_arithmetic_and_comparisons_to_native_object() {
        let source = "def compute(left: float, right: float) -> float:\n    total: float = left + right\n    scaled: float = total * 2.0\n    return -scaled / 2.0\n\ndef main() -> int:\n    value: float = compute(1.25, 2.75)\n    if value == -4.0:\n        return 0\n    return 1\n";
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("float.o");
        compile_source_to_object(source, &output).expect("float source should compile natively");
        let bytes = std::fs::read(output).expect("object bytes");
        let object = object::File::parse(bytes.as_slice()).expect("valid native object");
        assert!(
            object
                .symbols()
                .any(|symbol| symbol.name() == Ok("compute"))
        );
        assert!(object.symbols().any(|symbol| symbol.name() == Ok("main")));
    }

    #[test]
    fn refuses_integer_division_until_python_semantics_are_implemented() {
        let module = Module {
            functions: vec![Function {
                name: "hertz_divide".into(),
                parameters: vec![
                    Parameter {
                        name: "left".into(),
                        ty: Type::Int,
                    },
                    Parameter {
                        name: "right".into(),
                        ty: Type::Int,
                    },
                ],
                returns: Type::Int,
                body: vec![Statement::Return(Some(Expression::Binary {
                    op: BinaryOperator::FloorDivide,
                    left: Box::new(Expression::Name("left".into())),
                    right: Box::new(Expression::Name("right".into())),
                }))],
            }],
        };
        let directory = tempfile::tempdir().expect("tempdir");
        let output = directory.path().join("unsupported.o");
        let error = emit_object(&module, &output).expect_err("floor division must not miscompile");
        assert!(
            error.to_string().contains("FloorDivide"),
            "actual codegen error: {error}"
        );
        assert!(!output.exists());
    }
}

#[test]
fn backend_rejects_unverified_mir_before_object_emission() {
    let invalid = MirModule {
        functions: vec![MirFunction {
            name: "invalid".into(),
            parameters: vec![],
            returns: Type::None,
            locals: vec![],
            borrows: vec![],
            reference_bindings: vec![],
            blocks: vec![],
            entry: BlockId(0),
        }],
    };
    let directory = tempfile::tempdir().expect("tempdir");
    let output = directory.path().join("invalid.o");
    let error = emit_mir_object(&invalid, &output).expect_err("backend must reject invalid MIR");
    assert!(error.to_string().contains("entry block"));
    assert!(!output.exists());
}
