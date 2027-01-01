//! Deterministic source-module discovery and dependency ordering.
//!
//! This layer resolves source files and validates names in `from ... import ...`
//! against top-level declarations. It does not type-check imported call sites or
//! link multiple modules into native objects yet.

use hertz_parser::{ast::Stmt, parse_module_ast_with_diagnostics};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleUnit {
    /// Dotted module identity relative to a search root.
    pub name: String,
    /// Canonical source path selected by deterministic resolution.
    pub path: PathBuf,
    /// Direct dependencies in source declaration order, without duplicates.
    pub dependencies: Vec<String>,
    /// Top-level names that can be imported from this module.
    pub exports: BTreeSet<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleGraph {
    /// Modules keyed by dotted identity.
    pub modules: BTreeMap<String, ModuleUnit>,
    /// Dependency-first order, suitable for deterministic initialization.
    pub initialization_order: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleResolutionDiagnostic {
    pub code: &'static str,
    pub module: String,
    pub message: String,
}

/// Resolve the transitive import graph reachable from `entry`.
///
/// Resolution rules:
/// - Search roots are checked in caller-supplied order.
/// - `a.b` resolves to `a/b.hz`, then `a/b/__init__.hz` within each root.
/// - The first matching candidate wins; canonical paths prevent duplicate loads.
/// - Absolute imports are supported. Relative imports are rejected until package
///   identity and relative-import semantics are implemented end-to-end.
/// - Cycles are rejected with HRT2204 rather than assigned an unstable order.
///
/// # Errors
/// Returns parse, I/O, unresolved-import, and cycle diagnostics.
pub fn resolve_module_graph(
    entry: impl AsRef<Path>,
    search_roots: &[PathBuf],
) -> Result<ModuleGraph, Vec<ModuleResolutionDiagnostic>> {
    let entry = entry.as_ref();
    let roots = search_roots
        .iter()
        .map(|root| fs::canonicalize(root).unwrap_or_else(|_| root.clone()))
        .collect::<Vec<_>>();
    let entry_path = fs::canonicalize(entry).map_err(|error| {
        vec![ModuleResolutionDiagnostic {
            code: "HRT2201",
            module: "<entry>".into(),
            message: format!("cannot read entry module '{}': {error}", entry.display()),
        }]
    })?;
    let root = roots
        .iter()
        .find(|root| entry_path.starts_with(root))
        .cloned()
        .or_else(|| entry_path.parent().map(Path::to_path_buf))
        .unwrap_or_default();
    let entry_name = module_name_from_path(&entry_path, &root).ok_or_else(|| {
        vec![ModuleResolutionDiagnostic {
            code: "HRT2201",
            module: "<entry>".into(),
            message: "entry module is outside every usable search root".into(),
        }]
    })?;

    let mut builder = GraphBuilder {
        roots,
        modules: BTreeMap::new(),
        active: Vec::new(),
        diagnostics: Vec::new(),
    };
    builder.visit(entry_name, entry_path);
    if builder.diagnostics.is_empty() {
        let initialization_order = builder.order();
        Ok(ModuleGraph {
            modules: builder.modules,
            initialization_order,
        })
    } else {
        Err(builder.diagnostics)
    }
}

struct GraphBuilder {
    roots: Vec<PathBuf>,
    modules: BTreeMap<String, ModuleUnit>,
    active: Vec<String>,
    diagnostics: Vec<ModuleResolutionDiagnostic>,
}

impl GraphBuilder {
    #[allow(clippy::too_many_lines)]
    fn visit(&mut self, name: String, path: PathBuf) {
        if let Some(start) = self.active.iter().position(|item| item == &name) {
            let mut cycle = self.active[start..].to_vec();
            cycle.push(name.clone());
            self.diagnostics.push(ModuleResolutionDiagnostic {
                code: "HRT2204",
                module: name,
                message: format!("circular module dependency: {}", cycle.join(" -> ")),
            });
            return;
        }
        if self.modules.contains_key(&name) {
            return;
        }
        self.active.push(name.clone());
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) => {
                self.diagnostics.push(ModuleResolutionDiagnostic {
                    code: "HRT2201",
                    module: name.clone(),
                    message: format!("cannot read module '{}': {error}", path.display()),
                });
                self.active.pop();
                return;
            }
        };
        let ast = match parse_module_ast_with_diagnostics(&source) {
            Ok(ast) => ast,
            Err(errors) => {
                for error in errors {
                    self.diagnostics.push(ModuleResolutionDiagnostic {
                        code: "HRT2202",
                        module: name.clone(),
                        message: format!(
                            "{}:{}:{}: {}",
                            path.display(),
                            error.line,
                            error.column,
                            error.message
                        ),
                    });
                }
                self.active.pop();
                return;
            }
        };
        let mut dependencies = Vec::new();
        let mut exports = BTreeSet::new();
        for statement in ast.body {
            match &statement {
                Stmt::FunctionDef(function) => {
                    exports.insert(function.name.clone());
                }
                Stmt::ClassDef(class) => {
                    exports.insert(class.name.clone());
                }
                Stmt::AnnAssign {
                    target: hertz_parser::ast::Expr::Name(name),
                    ..
                } => {
                    exports.insert(name.clone());
                }
                Stmt::Assign { targets, .. } => {
                    for target in targets {
                        if let hertz_parser::ast::Expr::Name(name) = target {
                            exports.insert(name.clone());
                        }
                    }
                }
                _ => {}
            }
            let imports = match statement {
                Stmt::Import(aliases) => aliases
                    .into_iter()
                    .map(|alias| (alias.name, None, alias.as_name))
                    .collect::<Vec<_>>(),
                Stmt::ImportFrom {
                    module,
                    names,
                    level,
                } => {
                    if level != 0 {
                        self.diagnostics.push(ModuleResolutionDiagnostic {
                            code: "HRT2203", module: name.clone(),
                            message: "relative imports are not supported until package-relative identity is defined".into(),
                        });
                        continue;
                    }
                    names
                        .into_iter()
                        .map(|alias| (alias.name, module.clone(), alias.as_name))
                        .collect()
                }
                _ => continue,
            };
            for (import_name, from_module, _as_name) in imports {
                let Some(base) = from_module else {
                    if import_name.is_empty() {
                        continue;
                    }
                    let Some((dependency_name, dependency_path)) = self.resolve(&import_name)
                    else {
                        self.diagnostics.push(ModuleResolutionDiagnostic {
                            code: "HRT2201",
                            module: name.clone(),
                            message: format!("cannot resolve imported module '{import_name}'"),
                        });
                        continue;
                    };
                    if !dependencies.contains(&dependency_name) {
                        dependencies.push(dependency_name.clone());
                    }
                    self.visit(dependency_name, dependency_path);
                    continue;
                };
                if base.is_empty() {
                    continue;
                }
                let Some((dependency_name, dependency_path)) = self.resolve(&base) else {
                    self.diagnostics.push(ModuleResolutionDiagnostic {
                        code: "HRT2201",
                        module: name.clone(),
                        message: format!("cannot resolve imported module '{base}'"),
                    });
                    continue;
                };
                if !dependencies.contains(&dependency_name) {
                    dependencies.push(dependency_name.clone());
                }
                self.visit(dependency_name.clone(), dependency_path);
                if import_name == "*" {
                    continue;
                }
                let Some(imported_module) = self.modules.get(&dependency_name) else {
                    continue;
                };
                if imported_module.exports.contains(&import_name) {
                    continue;
                }
                // `from package import child` may refer to a package submodule.
                let child = format!("{base}.{import_name}");
                if let Some((child_name, child_path)) = self.resolve(&child) {
                    if !dependencies.contains(&child_name) {
                        dependencies.push(child_name.clone());
                    }
                    self.visit(child_name, child_path);
                } else {
                    self.diagnostics.push(ModuleResolutionDiagnostic {
                        code: "HRT2205", module: name.clone(),
                        message: format!("module '{base}' does not export '{import_name}' and submodule '{child}' was not found"),
                    });
                }
            }
        }
        self.modules.insert(
            name.clone(),
            ModuleUnit {
                name: name.clone(),
                path,
                dependencies,
                exports,
            },
        );
        self.active.pop();
    }

    fn resolve(&self, dotted: &str) -> Option<(String, PathBuf)> {
        if dotted.split('.').any(|part| {
            part.is_empty() || !part.chars().all(|c| c == '_' || c.is_ascii_alphanumeric())
        }) {
            return None;
        }
        let relative = dotted.split('.').collect::<PathBuf>();
        for root in &self.roots {
            let source = root.join(&relative).with_extension("hz");
            if source.is_file() {
                let canonical = fs::canonicalize(&source).ok()?;
                return Some((module_name_from_path(&canonical, root)?, canonical));
            }
            let package = root.join(&relative).join("__init__.hz");
            if package.is_file() {
                let canonical = fs::canonicalize(&package).ok()?;
                return Some((module_name_from_path(&canonical, root)?, canonical));
            }
        }
        None
    }

    fn order(&self) -> Vec<String> {
        fn append(
            name: &str,
            modules: &BTreeMap<String, ModuleUnit>,
            seen: &mut BTreeSet<String>,
            order: &mut Vec<String>,
        ) {
            if !seen.insert(name.to_owned()) {
                return;
            }
            if let Some(module) = modules.get(name) {
                for dependency in &module.dependencies {
                    append(dependency, modules, seen, order);
                }
                order.push(name.to_owned());
            }
        }
        let mut seen = BTreeSet::new();
        let mut order = Vec::new();
        for name in self.modules.keys() {
            append(name, &self.modules, &mut seen, &mut order);
        }
        order
    }
}

fn module_name_from_path(path: &Path, root: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    let mut components = relative
        .components()
        .map(|component| component.as_os_str().to_str())
        .collect::<Option<Vec<_>>>()?;
    let file = components.pop()?;
    if file == "__init__.hz" {
        // A package initializer is represented by its directory identity.
    } else {
        components.push(file.strip_suffix(".hz")?);
    }
    if components.is_empty() {
        return Some("__main__".into());
    }
    Some(components.join("."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture_root() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!("hertz-module-graph-{nonce}"))
    }

    #[test]
    fn resolves_dependencies_before_importer_deterministically() {
        let root = fixture_root();
        fs::create_dir_all(&root).expect("create root");
        fs::write(
            root.join("main.hz"),
            "import util\ndef main() -> int:\n    return 1\n",
        )
        .expect("write entry");
        fs::write(root.join("util.hz"), "def value() -> int:\n    return 2\n")
            .expect("write dependency");
        let graph = resolve_module_graph(root.join("main.hz"), std::slice::from_ref(&root))
            .expect("resolve graph");
        assert_eq!(graph.initialization_order, vec!["util", "main"]);
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn resolves_package_initializers_and_from_import_dependencies() {
        let root = fixture_root();
        fs::create_dir_all(root.join("pkg")).expect("create package");
        fs::write(
            root.join("main.hz"),
            "from pkg import item\ndef main() -> int:\n    return 1\n",
        )
        .expect("write entry");
        fs::write(
            root.join("pkg").join("__init__.hz"),
            "def item() -> int:\n    return 2\n",
        )
        .expect("write package initializer");
        let graph = resolve_module_graph(root.join("main.hz"), std::slice::from_ref(&root))
            .expect("resolve package graph");
        assert!(graph.modules.contains_key("pkg"));
        assert_eq!(graph.initialization_order, vec!["pkg", "main"]);
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn reports_missing_import_with_stable_diagnostic() {
        let root = fixture_root();
        fs::create_dir_all(&root).expect("create root");
        fs::write(
            root.join("main.hz"),
            "import absent\ndef main() -> int:\n    return 1\n",
        )
        .expect("write entry");
        let errors = resolve_module_graph(root.join("main.hz"), std::slice::from_ref(&root))
            .expect_err("missing import rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2201"));
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn rejects_missing_imported_symbol() {
        let root = fixture_root();
        fs::create_dir_all(&root).expect("create root");
        fs::write(root.join("main.hz"), "from util import absent\n").expect("write entry");
        fs::write(
            root.join("util.hz"),
            "def present() -> int:\n    return 1\n",
        )
        .expect("write util");
        let errors = resolve_module_graph(root.join("main.hz"), std::slice::from_ref(&root))
            .expect_err("missing export rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2205"));
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn resolves_from_imported_child_submodule() {
        let root = fixture_root();
        fs::create_dir_all(root.join("pkg")).expect("create package");
        fs::write(root.join("main.hz"), "from pkg import child\n").expect("write entry");
        fs::write(root.join("pkg").join("__init__.hz"), "pass\n").expect("write package");
        fs::write(
            root.join("pkg").join("child.hz"),
            "def value() -> int:\n    return 1\n",
        )
        .expect("write child");
        let graph = resolve_module_graph(root.join("main.hz"), std::slice::from_ref(&root))
            .expect("resolve child import");
        assert!(graph.modules.contains_key("pkg.child"));
        assert_eq!(graph.initialization_order, vec!["pkg", "pkg.child", "main"]);
        fs::remove_dir_all(root).expect("remove fixture");
    }

    #[test]
    fn reports_import_cycles_with_stable_diagnostic() {
        let root = fixture_root();
        fs::create_dir_all(&root).expect("create root");
        fs::write(
            root.join("a.hz"),
            "import b\ndef a() -> int:\n    return 1\n",
        )
        .expect("write a");
        fs::write(
            root.join("b.hz"),
            "import a\ndef b() -> int:\n    return 2\n",
        )
        .expect("write b");
        let errors = resolve_module_graph(root.join("a.hz"), std::slice::from_ref(&root))
            .expect_err("cycle rejected");
        assert!(errors.iter().any(|error| error.code == "HRT2204"));
        fs::remove_dir_all(root).expect("remove fixture");
    }
}
