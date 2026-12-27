//! Experimental Cranelift object-code backend for the Hertz typed IR.
//!
//! This backend deliberately supports only the verified integer/bool scalar
//! expression subset for now. Unsupported IR is rejected; it is never silently
//! routed through C source generation.

use std::{collections::BTreeMap, path::Path};

use cranelift_codegen::{
    ir::{AbiParam, InstBuilder, UserFuncName, condcodes::IntCC, types},
    settings,
    settings::Configurable,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use hertz_semantic::{
    BinaryOperator, Comparison, Expression, Function, Module as HertzModule, Statement,
    UnaryOperator, check_module, lower_source,
};
use hertz_types::Type;

#[derive(Debug)]
pub enum CodegenError {
    Backend(String),
    Unsupported(String),
    Semantic(String),
    Io(std::io::Error),
}
impl std::fmt::Display for CodegenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Backend(message) | Self::Unsupported(message) | Self::Semantic(message) => {
                f.write_str(message)
            }
            Self::Io(error) => write!(f, "{error}"),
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
        Type::Bool => Ok(types::I8),
        Type::None => Err(CodegenError::Unsupported(
            "None is not a value-bearing Cranelift ABI type".into(),
        )),
        other => Err(CodegenError::Unsupported(format!(
            "Cranelift backend does not yet lower {other}"
        ))),
    }
}

fn signature(
    module: &ObjectModule,
    function: &Function,
) -> Result<cranelift_codegen::ir::Signature, CodegenError> {
    let mut signature = module.make_signature();
    for parameter in &function.parameters {
        signature
            .params
            .push(AbiParam::new(clif_type(&parameter.ty)?));
    }
    if function.returns != Type::None {
        signature
            .returns
            .push(AbiParam::new(clif_type(&function.returns)?));
    }
    Ok(signature)
}

/// Generate a native object file from a type-checked Hertz IR module.
///
/// # Errors
/// Returns an error if the host ISA is unavailable, the IR uses an unsupported
/// construct/type, object generation fails, or the output cannot be written.
pub fn emit_object(module: &HertzModule, output: &Path) -> Result<(), CodegenError> {
    let mut flag_builder = settings::builder();
    flag_builder
        .set("is_pic", "true")
        .map_err(|e| CodegenError::Backend(format!("{e:?}")))?;
    let isa_builder =
        cranelift_native::builder().map_err(|error| CodegenError::Backend(error.to_owned()))?;
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .map_err(|e| CodegenError::Backend(format!("{e:?}")))?;
    let object_builder = ObjectBuilder::new(isa, "hertz-module", default_libcall_names())
        .map_err(|e| CodegenError::Backend(format!("{e:?}")))?;
    let mut object = ObjectModule::new(object_builder);

    let mut function_ids = BTreeMap::<String, FuncId>::new();
    for function in &module.functions {
        let sig = signature(&object, function)?;
        let id = object
            .declare_function(&function.name, Linkage::Export, &sig)
            .map_err(|e| CodegenError::Backend(format!("{e:?}")))?;
        function_ids.insert(function.name.clone(), id);
    }

    let mut context = object.make_context();
    let mut builder_context = FunctionBuilderContext::new();
    for function in &module.functions {
        let id = function_ids[&function.name];
        context.func.signature = signature(&object, function)?;
        context.func.name = UserFuncName::user(0, id.as_u32());
        {
            let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
            let entry = builder.create_block();
            builder.append_block_params_for_function_params(entry);
            builder.switch_to_block(entry);
            builder.seal_block(entry);
            let mut variables = BTreeMap::new();
            for (index, parameter) in function.parameters.iter().enumerate() {
                let ty = clif_type(&parameter.ty)?;
                let variable = builder.declare_var(ty);
                let value = builder.block_params(entry)[index];
                builder.def_var(variable, value);
                variables.insert(parameter.name.clone(), variable);
            }
            let returned = emit_statements(
                &function.body,
                &mut builder,
                &mut variables,
                &function_ids,
                &mut object,
            )?;
            if !returned {
                if function.returns == Type::None {
                    builder.ins().return_(&[]);
                } else {
                    return Err(CodegenError::Unsupported(format!(
                        "function '{}' can reach its end without returning",
                        function.name
                    )));
                }
            }
            builder.seal_all_blocks();
            builder.finalize(object.target_config());
        }
        object
            .define_function(id, &mut context)
            .map_err(|e| CodegenError::Backend(format!("{e:?}")))?;
        object.clear_context(&mut context);
    }
    #[cfg(target_os = "windows")]
    if function_ids.contains_key("main") {
        emit_windows_entrypoint(&mut object, &function_ids)?;
    }

    let product = object.finish();
    let bytes = product
        .emit()
        .map_err(|e| CodegenError::Backend(format!("{e:?}")))?;
    std::fs::write(output, bytes)?;
    Ok(())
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

#[allow(clippy::too_many_lines)]
fn emit_statements(
    statements: &[Statement],
    builder: &mut FunctionBuilder<'_>,
    variables: &mut BTreeMap<String, cranelift_frontend::Variable>,
    functions: &BTreeMap<String, FuncId>,
    module: &mut ObjectModule,
) -> Result<bool, CodegenError> {
    for statement in statements {
        match statement {
            Statement::Let {
                name,
                annotation,
                value,
            } => {
                if variables.contains_key(name) {
                    return Err(CodegenError::Unsupported(format!(
                        "duplicate local '{name}' in codegen"
                    )));
                }
                let initial = emit_expression(value, builder, variables, functions, module)?;
                let variable = builder.declare_var(clif_type(annotation)?);
                builder.def_var(variable, initial);
                variables.insert(name.clone(), variable);
            }
            Statement::Assign { name, value } => {
                let variable = variables.get(name).copied().ok_or_else(|| {
                    CodegenError::Unsupported(format!(
                        "assignment to unknown local '{name}' in codegen"
                    ))
                })?;
                let value = emit_expression(value, builder, variables, functions, module)?;
                builder.def_var(variable, value);
            }
            Statement::Return(value) => {
                let results = if let Some(expression) = value {
                    vec![emit_expression(
                        expression, builder, variables, functions, module,
                    )?]
                } else {
                    Vec::new()
                };
                builder.ins().return_(&results);
                return Ok(true);
            }
            Statement::If {
                condition,
                then_body,
                else_body,
            } => {
                let condition_value =
                    emit_expression(condition, builder, variables, functions, module)?;
                let condition = builder
                    .ins()
                    .icmp_imm_s(IntCC::NotEqual, condition_value, 0);
                let then_block = builder.create_block();
                let else_block = builder.create_block();
                builder
                    .ins()
                    .brif(condition, then_block, &[], else_block, &[]);
                builder.seal_block(then_block);
                builder.seal_block(else_block);

                let before = variables.clone();
                builder.switch_to_block(then_block);
                let mut then_variables = before.clone();
                let then_terminated =
                    emit_statements(then_body, builder, &mut then_variables, functions, module)?;
                if then_terminated {
                    builder.switch_to_block(else_block);
                    let mut else_variables = before;
                    let else_terminated = emit_statements(
                        else_body,
                        builder,
                        &mut else_variables,
                        functions,
                        module,
                    )?;
                    if else_terminated {
                        return Ok(true);
                    }
                    let merge = builder.create_block();
                    builder.ins().jump(merge, &[]);
                    builder.switch_to_block(merge);
                    builder.seal_block(merge);
                } else {
                    let merge = builder.create_block();
                    builder.ins().jump(merge, &[]);
                    builder.switch_to_block(else_block);
                    let mut else_variables = before;
                    let else_terminated = emit_statements(
                        else_body,
                        builder,
                        &mut else_variables,
                        functions,
                        module,
                    )?;
                    if !else_terminated {
                        builder.ins().jump(merge, &[]);
                    }
                    builder.switch_to_block(merge);
                    builder.seal_block(merge);
                }
            }
            Statement::While { condition, body } => {
                let header = builder.create_block();
                let loop_body = builder.create_block();
                let exit = builder.create_block();
                builder.ins().jump(header, &[]);
                builder.switch_to_block(header);
                let condition_value =
                    emit_expression(condition, builder, variables, functions, module)?;
                let condition = builder
                    .ins()
                    .icmp_imm_s(IntCC::NotEqual, condition_value, 0);
                builder.ins().brif(condition, loop_body, &[], exit, &[]);
                builder.seal_block(loop_body);
                builder.switch_to_block(loop_body);
                let mut body_variables = variables.clone();
                let body_terminated =
                    emit_statements(body, builder, &mut body_variables, functions, module)?;
                if !body_terminated {
                    builder.ins().jump(header, &[]);
                }
                builder.seal_block(header);
                builder.seal_block(exit);
                builder.switch_to_block(exit);
            }
            Statement::Pass => {}
            other @ Statement::Expression(_) => {
                return Err(CodegenError::Unsupported(format!(
                    "statement {other:?} is not yet lowered by Cranelift"
                )));
            }
        }
    }
    Ok(false)
}

/// Parse, lower, type-check and emit a native object from Hertz source.
///
/// # Errors
/// Returns syntax, semantic, lowering, backend or filesystem diagnostics.
pub fn compile_source_to_object(source: &str, output: &Path) -> Result<(), CodegenError> {
    let module = lower_source(source).map_err(|diagnostics| {
        CodegenError::Semantic(
            diagnostics
                .into_iter()
                .map(|diagnostic| format!("{}: {}", diagnostic.function, diagnostic.message))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })?;
    check_module(&module).map_err(|diagnostics| {
        CodegenError::Semantic(
            diagnostics
                .into_iter()
                .map(|diagnostic| format!("{}: {}", diagnostic.function, diagnostic.message))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })?;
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
    emit_object(&module, output)
}

fn emit_expression(
    expression: &Expression,
    builder: &mut FunctionBuilder<'_>,
    variables: &BTreeMap<String, cranelift_frontend::Variable>,
    functions: &BTreeMap<String, FuncId>,
    module: &mut ObjectModule,
) -> Result<cranelift_codegen::ir::Value, CodegenError> {
    match expression {
        Expression::Int(value) => Ok(builder.ins().iconst(types::I64, *value)),
        Expression::Bool(value) => Ok(builder.ins().iconst(types::I8, i64::from(*value))),
        Expression::Name(name) => variables
            .get(name)
            .map(|variable| builder.use_var(*variable))
            .ok_or_else(|| CodegenError::Unsupported(format!("unknown local '{name}' in codegen"))),
        Expression::Unary { op, value } => {
            let value = emit_expression(value, builder, variables, functions, module)?;
            match op {
                UnaryOperator::Positive => Ok(value),
                UnaryOperator::Negative => Ok(builder.ins().ineg(value)),
                UnaryOperator::Not => {
                    let result = builder.ins().icmp_imm_s(IntCC::Equal, value, 0);
                    let yes = builder.ins().iconst(types::I8, 1);
                    let no = builder.ins().iconst(types::I8, 0);
                    Ok(builder.ins().select(result, yes, no))
                }
            }
        }
        Expression::Compare { op, left, right } => {
            let left = emit_expression(left, builder, variables, functions, module)?;
            let right = emit_expression(right, builder, variables, functions, module)?;
            let condition = match op {
                Comparison::Equal => IntCC::Equal,
                Comparison::NotEqual => IntCC::NotEqual,
                Comparison::Less => IntCC::SignedLessThan,
                Comparison::LessEqual => IntCC::SignedLessThanOrEqual,
                Comparison::Greater => IntCC::SignedGreaterThan,
                Comparison::GreaterEqual => IntCC::SignedGreaterThanOrEqual,
            };
            let result = builder.ins().icmp(condition, left, right);
            let yes = builder.ins().iconst(types::I8, 1);
            let no = builder.ins().iconst(types::I8, 0);
            Ok(builder.ins().select(result, yes, no))
        }
        Expression::Binary { op, left, right } => {
            let left = emit_expression(left, builder, variables, functions, module)?;
            let right = emit_expression(right, builder, variables, functions, module)?;
            let value = match op {
                BinaryOperator::Add => builder.ins().iadd(left, right),
                BinaryOperator::Subtract => builder.ins().isub(left, right),
                BinaryOperator::Multiply => builder.ins().imul(left, right),
                BinaryOperator::Divide | BinaryOperator::FloorDivide | BinaryOperator::Modulo => {
                    return Err(CodegenError::Unsupported(format!(
                        "integer operator {op:?} is not lowered until Hertz division/modulo semantics are implemented exactly"
                    )));
                }
            };
            Ok(value)
        }
        Expression::Call {
            function,
            arguments,
        } => {
            let id = functions.get(function).ok_or_else(|| {
                CodegenError::Unsupported(format!("unknown function '{function}' in codegen"))
            })?;
            let local = module.declare_func_in_func(*id, builder.func);
            let args = arguments
                .iter()
                .map(|argument| emit_expression(argument, builder, variables, functions, module))
                .collect::<Result<Vec<_>, _>>()?;
            let call = builder.ins().call(local, &args);
            builder.inst_results(call).first().copied().ok_or_else(|| {
                CodegenError::Unsupported(format!("void function '{function}' used as a value"))
            })
        }
        other => Err(CodegenError::Unsupported(format!(
            "expression {other:?} is not yet lowered by Cranelift"
        ))),
    }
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
        assert!(error.to_string().contains("not lowered"));
        assert!(!output.exists());
    }
}
