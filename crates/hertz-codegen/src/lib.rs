//! Experimental Cranelift object-code backend for the Hertz typed IR.
//!
//! This backend deliberately supports only the verified integer/bool scalar
//! expression subset for now. Unsupported IR is rejected; it is never silently
//! routed through C source generation.

use std::{collections::BTreeMap, path::Path};

use cranelift_codegen::{
    ir::{AbiParam, InstBuilder, UserFuncName, types},
    settings,
    settings::Configurable,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use hertz_semantic::{BinaryOperator, Expression, Function, Module as HertzModule, Statement};
use hertz_types::Type;

#[derive(Debug)]
pub enum CodegenError {
    Backend(String),
    Unsupported(String),
    Io(std::io::Error),
}
impl std::fmt::Display for CodegenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Backend(message) | Self::Unsupported(message) => f.write_str(message),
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
        .map_err(|e| CodegenError::Backend(e.to_string()))?;
    let isa_builder =
        cranelift_native::builder().map_err(|error| CodegenError::Backend(error.to_owned()))?;
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .map_err(|e| CodegenError::Backend(e.to_string()))?;
    let object_builder = ObjectBuilder::new(isa, "hertz-module", default_libcall_names())
        .map_err(|e| CodegenError::Backend(e.to_string()))?;
    let mut object = ObjectModule::new(object_builder);

    let mut function_ids = BTreeMap::<String, FuncId>::new();
    for function in &module.functions {
        let sig = signature(&object, function)?;
        let id = object
            .declare_function(&function.name, Linkage::Export, &sig)
            .map_err(|e| CodegenError::Backend(e.to_string()))?;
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
            let mut returned = false;
            for statement in &function.body {
                match statement {
                    Statement::Return(value) => {
                        let result = if let Some(expression) = value {
                            vec![emit_expression(
                                expression,
                                &mut builder,
                                &variables,
                                &function_ids,
                                &mut object,
                            )?]
                        } else {
                            Vec::new()
                        };
                        builder.ins().return_(&result);
                        returned = true;
                        break;
                    }
                    Statement::Pass => {}
                    other => {
                        return Err(CodegenError::Unsupported(format!(
                            "statement {other:?} is not yet lowered by Cranelift"
                        )));
                    }
                }
            }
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
            .map_err(|e| CodegenError::Backend(e.to_string()))?;
        object.clear_context(&mut context);
    }
    let product = object.finish();
    let bytes = product
        .emit()
        .map_err(|e| CodegenError::Backend(e.to_string()))?;
    std::fs::write(output, bytes)?;
    Ok(())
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
    use super::emit_object;
    use hertz_semantic::{BinaryOperator, Expression, Function, Module, Parameter, Statement};
    use hertz_types::Type;
    use object::Object;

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
