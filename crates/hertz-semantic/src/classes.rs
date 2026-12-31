//! Declaration-level class model for the first statically typed object profile.
//!
//! This module validates class/member declarations and builds nominal signatures.
//! It intentionally does not claim instance allocation, field access lowering,
//! constructor execution, inheritance, or native object support.

use super::{Diagnostic, Function, Module, Parameter, check_module};
use hertz_parser::ast::{Expr, Stmt};
use hertz_types::Type;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassField {
    pub name: String,
    pub ty: Type,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassMethod {
    pub name: String,
    pub parameters: Vec<(String, Type)>,
    pub returns: Type,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassDeclaration {
    pub name: String,
    pub fields: BTreeMap<String, ClassField>,
    pub methods: BTreeMap<String, ClassMethod>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassDiagnostic {
    pub code: &'static str,
    pub class: String,
    pub message: String,
}

/// Extract and validate typed class declarations from a parsed Hertz source file.
///
/// The accepted initial profile permits classes without bases/decorators/type
/// parameters, annotated fields without initializers, and explicitly typed
/// instance methods whose first parameter is `self`. `__init__` must return
/// `None`. Member bodies are parsed but are not yet lowered against field types.
///
/// # Errors
/// Returns deterministic declaration diagnostics for unsupported or invalid
/// class, field, method and constructor declarations.
#[allow(clippy::too_many_lines)]
pub fn analyze_class_declarations(
    source: &str,
) -> Result<BTreeMap<String, ClassDeclaration>, Vec<ClassDiagnostic>> {
    let module = hertz_parser::parse_module_ast_with_diagnostics(source).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| ClassDiagnostic {
                code: error.code,
                class: "<module>".into(),
                message: format!("{}:{}: {}", error.line, error.column, error.message),
            })
            .collect::<Vec<_>>()
    })?;
    let class_names = module
        .body
        .iter()
        .filter_map(|statement| match statement {
            Stmt::ClassDef(class) => Some(class.name.clone()),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    let mut classes = BTreeMap::new();
    let mut diagnostics = Vec::new();
    let mut method_functions = Vec::new();
    for statement in module.body {
        let Stmt::ClassDef(class) = statement else {
            continue;
        };
        if !class.bases.is_empty() {
            diagnostics.push(error(
                &class.name,
                "HRT2301",
                "base classes and inheritance are not supported by the initial class profile",
            ));
            continue;
        }
        if !class.decorators.is_empty()
            || !class.type_parameters.is_empty()
            || !class.keywords.is_empty()
        {
            diagnostics.push(error(
                &class.name,
                "HRT2301",
                "class decorators, generic parameters and metaclass keywords are not supported",
            ));
            continue;
        }
        let mut declaration = ClassDeclaration {
            name: class.name.clone(),
            fields: BTreeMap::new(),
            methods: BTreeMap::new(),
        };
        for member in class.body {
            match member {
                Stmt::Assign { targets, .. } => {
                    for target in targets {
                        if let Expr::Name(name) = target {
                            diagnostics.push(error(
                                &class.name,
                                "HRT2303",
                                format!("field '{name}' requires an explicit type annotation"),
                            ));
                        } else {
                            diagnostics.push(error(
                                &class.name,
                                "HRT2302",
                                "class field target must be a simple name",
                            ));
                        }
                    }
                }
                Stmt::AnnAssign {
                    target,
                    annotation,
                    value,
                    ..
                } => {
                    let Expr::Name(name) = target else {
                        diagnostics.push(error(
                            &class.name,
                            "HRT2302",
                            "class field target must be a simple name",
                        ));
                        continue;
                    };
                    if value.is_some() {
                        diagnostics.push(error(&class.name, "HRT2303", format!("field '{name}' initializers are not supported; declare the field and initialize it in __init__")));
                        continue;
                    }
                    let Some(ty) = super::annotation_type_with_classes(&annotation, &class_names)
                    else {
                        diagnostics.push(error(
                            &class.name,
                            "HRT2302",
                            format!("field '{name}' requires a supported explicit type annotation"),
                        ));
                        continue;
                    };
                    if declaration.fields.contains_key(&name)
                        || declaration.methods.contains_key(&name)
                    {
                        diagnostics.push(error(
                            &class.name,
                            "HRT2305",
                            format!("duplicate class member '{name}'"),
                        ));
                        continue;
                    }
                    declaration
                        .fields
                        .insert(name.clone(), ClassField { name, ty });
                }
                Stmt::FunctionDef(method) => {
                    if method.is_async
                        || !method.decorators.is_empty()
                        || !method.type_parameters.is_empty()
                    {
                        diagnostics.push(error(
                            &class.name,
                            "HRT2306",
                            format!(
                                "method '{}' uses unsupported async, decorator or generic syntax",
                                method.name
                            ),
                        ));
                        continue;
                    }
                    let Some(first) = method.parameters.first() else {
                        diagnostics.push(error(
                            &class.name,
                            "HRT2307",
                            format!(
                                "instance method '{}' must declare self as its first parameter",
                                method.name
                            ),
                        ));
                        continue;
                    };
                    if first.name != "self"
                        || first.kind != hertz_parser::ast::ParameterKind::PositionalOrKeyword
                        || first.default.is_some()
                    {
                        diagnostics.push(error(&class.name, "HRT2307", format!("instance method '{}' must have an un-defaulted self parameter first", method.name)));
                        continue;
                    }
                    let mut parameters = vec![("self".into(), Type::Named(class.name.clone()))];
                    let mut valid = true;
                    for parameter in method.parameters.iter().skip(1) {
                        if parameter.default.is_some()
                            || parameter.kind
                                != hertz_parser::ast::ParameterKind::PositionalOrKeyword
                        {
                            diagnostics.push(error(&class.name, "HRT2308", format!("method '{}' currently supports only required positional-or-keyword parameters", method.name)));
                            valid = false;
                            break;
                        }
                        let Some(ty) = parameter.annotation.as_ref().and_then(|annotation| {
                            super::annotation_type_with_classes(annotation, &class_names)
                        }) else {
                            diagnostics.push(error(&class.name, "HRT2308", format!("parameter '{}' in method '{}' requires an explicit supported type", parameter.name, method.name)));
                            valid = false;
                            break;
                        };
                        parameters.push((parameter.name.clone(), ty));
                    }
                    let Some(returns) = method.returns.as_ref().and_then(|annotation| {
                        super::annotation_type_with_classes(annotation, &class_names)
                    }) else {
                        diagnostics.push(error(
                            &class.name,
                            "HRT2309",
                            format!(
                                "method '{}' requires an explicit supported return annotation",
                                method.name
                            ),
                        ));
                        continue;
                    };
                    if method.name == "__init__" && returns != Type::None {
                        diagnostics.push(error(
                            &class.name,
                            "HRT2310",
                            "__init__ must be annotated with -> None",
                        ));
                        continue;
                    }
                    if !valid {
                        continue;
                    }
                    if declaration.methods.contains_key(&method.name)
                        || declaration.fields.contains_key(&method.name)
                    {
                        diagnostics.push(error(
                            &class.name,
                            "HRT2305",
                            format!("duplicate class member '{}'", method.name),
                        ));
                        continue;
                    }
                    let function_name = format!("{}.{}", class.name, method.name);
                    let mut known_variables = parameters
                        .iter()
                        .map(|(name, ty)| (name.clone(), ty.clone()))
                        .collect::<BTreeMap<_, _>>();
                    let mut body_diagnostics: Vec<Diagnostic> = Vec::new();
                    let body = super::lower_statements(
                        &method.body,
                        &function_name,
                        &mut known_variables,
                        &class_names,
                        &mut body_diagnostics,
                    );
                    diagnostics.extend(body_diagnostics.into_iter().map(|diagnostic| {
                        error(
                            &class.name,
                            "HRT2311",
                            format!("method '{}': {}", method.name, diagnostic.message),
                        )
                    }));
                    method_functions.push(Function {
                        name: function_name,
                        parameters: parameters
                            .iter()
                            .map(|(name, ty)| Parameter {
                                name: name.clone(),
                                ty: ty.clone(),
                            })
                            .collect(),
                        returns: returns.clone(),
                        body,
                    });
                    declaration.methods.insert(
                        method.name.clone(),
                        ClassMethod {
                            name: method.name,
                            parameters,
                            returns,
                        },
                    );
                }
                Stmt::Pass => {}
                other => diagnostics.push(error(
                    &class.name,
                    "HRT2301",
                    format!("unsupported class member declaration: {other:?}"),
                )),
            }
        }
        if classes.insert(class.name.clone(), declaration).is_some() {
            diagnostics.push(error(&class.name, "HRT2300", "duplicate class declaration"));
        }
    }
    if diagnostics.is_empty()
        && let Err(method_errors) = check_module(&Module {
            functions: method_functions,
        })
    {
        diagnostics.extend(
            method_errors
                .into_iter()
                .map(|diagnostic| error(&diagnostic.function, "HRT2311", diagnostic.message)),
        );
    }
    if diagnostics.is_empty() {
        Ok(classes)
    } else {
        Err(diagnostics)
    }
}

fn error(class: &str, code: &'static str, message: impl Into<String>) -> ClassDiagnostic {
    ClassDiagnostic {
        code,
        class: class.into(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_typed_fields_and_instance_method_signatures() {
        let source = "class Account:\n    balance: int\n    def __init__(self, opening: int) -> None:\n        pass\n    def amount(self) -> int:\n        return 1\n";
        let classes = analyze_class_declarations(source).expect("valid class declarations");
        let account = &classes["Account"];
        assert_eq!(account.fields["balance"].ty, Type::Int);
        assert_eq!(
            account.methods["__init__"].parameters[0].1,
            Type::Named("Account".into())
        );
        assert_eq!(account.methods["amount"].returns, Type::Int);
    }

    #[test]
    fn rejects_untyped_fields_and_invalid_constructor_return_types() {
        let source =
            "class Account:\n    balance = 0\n    def __init__(self) -> int:\n        pass\n";
        let errors = analyze_class_declarations(source).expect_err("invalid class rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2303"));
        assert!(errors.iter().any(|error| error.code == "HRT2310"));
    }

    #[test]
    fn rejects_inheritance_until_object_layout_is_supported() {
        let source = "class Savings(Account):\n    pass\n";
        let errors = analyze_class_declarations(source).expect_err("inheritance rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2301"));
    }

    #[test]
    fn rejects_duplicate_members() {
        let source = "class Account:\n    balance: int\n    balance: float\n";
        let errors = analyze_class_declarations(source).expect_err("duplicate rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2305"));
    }

    #[test]
    fn rejects_non_none_init_return_type() {
        let source = "class Account:\n    def __init__(self) -> int:\n        return 1\n";
        let errors = analyze_class_declarations(source).expect_err("invalid init rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2310"));
    }

    #[test]
    fn ignores_non_class_top_level_declarations() {
        let source = "def helper(value: int) -> int:\n    return value\n";
        assert!(
            analyze_class_declarations(source)
                .expect("module")
                .is_empty()
        );
    }

    #[test]
    fn accepts_empty_class_body() {
        let source = "class Marker:\n    pass\n";
        assert!(
            analyze_class_declarations(source)
                .expect("empty class")
                .contains_key("Marker")
        );
    }

    #[test]
    fn rejects_method_without_self() {
        let source = "class Account:\n    def amount(value: int) -> int:\n        return value\n";
        let errors = analyze_class_declarations(source).expect_err("missing self rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2307"));
    }

    #[test]
    fn rejects_untyped_method_parameter() {
        let source = "class Account:\n    def set(self, value) -> None:\n        pass\n";
        let errors = analyze_class_declarations(source).expect_err("untyped arg rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2308"));
    }

    #[test]
    fn rejects_unannotated_method_return() {
        let source = "class Account:\n    def amount(self):\n        return 1\n";
        let errors = analyze_class_declarations(source).expect_err("return annotation required");
        assert!(errors.iter().any(|error| error.code == "HRT2309"));
    }

    #[test]
    fn checks_method_body_return_types() {
        let source = "class Account:\n    def amount(self) -> int:\n        return \"wrong\"\n";
        let errors = analyze_class_declarations(source).expect_err("bad return type rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2311"));
    }

    #[test]
    fn supports_nominal_class_annotations_and_forward_references() {
        let source = "class Account:
    owner: Person
    def set_owner(self, value: Person) -> Person:
        return value
class Person:
    account: Account
";
        let classes = analyze_class_declarations(source).expect("nominal class references");
        assert_eq!(
            classes["Account"].fields["owner"].ty,
            Type::Named("Person".into())
        );
        assert_eq!(
            classes["Account"].methods["set_owner"].parameters[1].1,
            Type::Named("Person".into())
        );
        assert_eq!(
            classes["Person"].fields["account"].ty,
            Type::Named("Account".into())
        );
    }

    #[test]
    fn accepts_typed_container_fields() {
        let source = "class Account:\n    tags: list[str]\n    balances: dict[str, int]\n";
        let classes = analyze_class_declarations(source).expect("container fields");
        assert_eq!(
            classes["Account"].fields["tags"].ty,
            Type::List(Box::new(Type::Str))
        );
    }
}
