mod updater;

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Parse source using the Hertz-owned Rust parser for the selected syntax profile.
/// Parsing is independent from Python; semantic and native lowering are separate
/// stages with their own explicit implementation coverage.
fn parse_source(path: &Path, format: &str) -> Result<(), String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("{}: cannot read source: {error}", path.display()))?;
    let parsed = hertz_parser::parse_source_diagnostics(&source, &path.display().to_string())
        .map_err(|items| render_diagnostics(items, &source, format))?;

    println!(
        "OK: Hertz-owned Rust parser parsed the syntax profile; {} top-level statement(s).",
        parsed.top_level_statements
    );
    Ok(())
}

fn check_source(path: &Path, format: &str) -> Result<(), String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("{}: cannot read source: {error}", path.display()))?;
    let checked = hertz_semantic::check_source(&source).map_err(|diagnostics| {
        render_diagnostics(
            diagnostics
                .into_iter()
                .map(|diagnostic| diagnostic.into_shared(Some(&path.display().to_string()))),
            &source,
            format,
        )
    })?;
    println!(
        "OK: Rust-native semantic check passed; {} function(s) checked.",
        checked.functions.len()
    );
    Ok(())
}

fn render_diagnostics(
    diagnostics: impl IntoIterator<Item = hertz_diagnostics::Diagnostic>,
    source: &str,
    format: &str,
) -> String {
    let diagnostics = diagnostics.into_iter().collect::<Vec<_>>();
    if format == "json" {
        format!(
            "[{}]",
            diagnostics
                .iter()
                .map(hertz_diagnostics::Diagnostic::to_json)
                .collect::<Vec<_>>()
                .join(",")
        )
    } else {
        diagnostics
            .iter()
            .map(|diagnostic| diagnostic.render_with_source(source))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn requested_diagnostic_format(args: &[String]) -> Result<&str, String> {
    let format = args
        .iter()
        .find_map(|argument| argument.strip_prefix("--format="))
        .or_else(|| {
            args.windows(2)
                .find(|pair| pair[0] == "--format")
                .map(|pair| pair[1].as_str())
        })
        .unwrap_or("text");
    match format {
        "text" | "json" => Ok(format),
        other => Err(format!(
            "unsupported diagnostic format '{other}'; use text or json"
        )),
    }
}

fn build_native(source_path: &Path) -> Result<PathBuf, String> {
    let source_path = fs::canonicalize(source_path)
        .map_err(|error| format!("cannot resolve source path: {error}"))?;
    let source = fs::read_to_string(&source_path)
        .map_err(|error| format!("{}: cannot read source: {error}", source_path.display()))?;
    let object_path = source_path.with_extension(if cfg!(windows) { "hz.obj" } else { "hz.o" });
    let executable_path = source_path.with_extension(if cfg!(windows) {
        "hz-bin.exe"
    } else {
        "hz-bin"
    });
    hertz_codegen::compile_source_to_object(&source, &object_path)
        .map_err(|error| format!("native compilation failed: {error}"))?;
    let link_result = hertz_linker::link_object(&object_path, &executable_path)
        .map_err(|error| format!("native linking failed: {error}"));
    let _ = fs::remove_file(&object_path);
    link_result?;
    Ok(executable_path)
}

fn link_object_file(object_path: &Path) -> Result<PathBuf, String> {
    let object_path = fs::canonicalize(object_path)
        .map_err(|error| format!("cannot resolve object path: {error}"))?;
    let executable_path = object_path.with_extension(if cfg!(windows) { "exe" } else { "" });
    hertz_linker::link_object(&object_path, &executable_path)
        .map_err(|error| format!("native linking failed: {error}"))?;
    Ok(executable_path)
}

const PLANNED_COMMANDS: &[&str] = &[
    "init", "search", "info", "add", "remove", "install", "list", "update", "build", "publish",
    "test", "fmt", "lint", "doc", "repl", "lsp",
];

fn is_planned_command(command: &str) -> bool {
    PLANNED_COMMANDS.contains(&command)
}

fn usage() {
    println!("hz {VERSION} — Hertz Python-syntax native compiler prototype");
    println!("Usage:");
    println!("  hz parse <file.py|file.hz>    Parse source with the Rust-native parser");
    println!("      --format text|json        Select diagnostic output format (default: text)");
    println!(
        "  hz check <file.py|file.hz>    Parse and statically check the Rust-supported subset"
    );
    println!("  hz object <file.py|file.hz>   Produce a native object file with Cranelift");
    println!("  hz link <file.o|file.obj>     Link a Hertz object into a native executable");
    println!("  hz compile <file.py|file.hz>  Compile and link a native executable");
    println!("  hz run <file.py|file.hz>      Compile, link and execute a native program");
    println!("  hz version");
    println!("  hz self-update [--check] [--version VERSION]");
    println!("  hz doctor");
    println!("  hz status");
    println!();
    println!("Planned package commands (not implemented yet):");
    println!("  hz init       Initialize a Hertz project");
    println!("  hz search     Search the Spectrum package registry");
    println!("  hz info       Show package information");
    println!("  hz add        Add a dependency");
    println!("  hz remove     Remove a dependency");
    println!("  hz install    Install project dependencies");
    println!("  hz list       List installed packages");
    println!("  hz update     Update dependencies");
    println!("  hz build      Build a project distribution");
    println!("  hz publish    Publish a package to Spectrum");
    println!();
    println!("Planned developer commands: test, fmt, lint, doc, repl, lsp.");
}

#[allow(clippy::too_many_lines)]
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("help" | "--help" | "-h") | None => {
            usage();
            ExitCode::SUCCESS
        }
        Some("version" | "--version" | "-V") => {
            println!("hz {VERSION}");
            ExitCode::SUCCESS
        }
        Some("self-update") => match updater::run(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("hz self-update: {error}");
                ExitCode::FAILURE
            }
        },
        Some("doctor") => match hertz_linker::check_environment() {
            Ok(summary) => {
                println!("{summary}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("hz doctor: {error}");
                ExitCode::FAILURE
            }
        },
        Some("status") => {
            println!("Hertz {VERSION}");
            println!("Parser: Rust-native Python grammar parser");
            println!("Semantic checker: Rust-native typed scalar subset");
            println!("Native backend: Cranelift object code for the restricted typed subset");
            println!(
                "Native linker: GNU ld + glibc CRT (Linux); MSVC link.exe + Windows SDK (Windows)"
            );
            println!(
                "Runtime: minimal native process entrypoint; no general-purpose Hertz runtime"
            );
            println!("Python frontend/C source generation: removed from the CLI execution path");
            println!("CLI executable: hz");
            println!(
                "Planned package commands: init, search, info, add, remove, install, list, update, build, publish."
            );
            ExitCode::SUCCESS
        }
        Some("parse") => {
            if args.len() < 2 {
                eprintln!("error: missing source file");
                usage();
                return ExitCode::from(2);
            }
            let format = match requested_diagnostic_format(&args[2..]) {
                Ok(format) => format,
                Err(error) => {
                    eprintln!("hz: {error}");
                    return ExitCode::from(2);
                }
            };
            match parse_source(Path::new(&args[1]), format) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    if format == "json" {
                        eprintln!("{error}");
                    } else {
                        eprintln!("hz: error: {error}");
                    }
                    ExitCode::FAILURE
                }
            }
        }
        Some("check") => {
            if args.len() < 2 {
                eprintln!("error: missing source file");
                usage();
                return ExitCode::from(2);
            }
            let format = match requested_diagnostic_format(&args[2..]) {
                Ok(format) => format,
                Err(error) => {
                    eprintln!("hz: {error}");
                    return ExitCode::from(2);
                }
            };
            match check_source(Path::new(&args[1]), format) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    if format == "json" {
                        eprintln!("{error}");
                    } else {
                        eprintln!("hz: error: {error}");
                    }
                    ExitCode::FAILURE
                }
            }
        }
        Some("graph") => {
            if args.len() < 2 {
                eprintln!("error: missing entry source file");
                usage();
                return ExitCode::from(2);
            }
            let entry = PathBuf::from(&args[1]);
            let mut roots = vec![
                entry
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .to_path_buf(),
            ];
            let mut index = 2;
            while index < args.len() {
                if args[index] == "--search-root" {
                    if let Some(root) = args.get(index + 1) {
                        roots.push(PathBuf::from(root));
                        index += 2;
                    } else {
                        eprintln!("hz graph: --search-root requires a directory");
                        return ExitCode::from(2);
                    }
                } else {
                    eprintln!("hz graph: unknown argument '{}'", args[index]);
                    return ExitCode::from(2);
                }
            }
            match hertz_semantic::module_graph::resolve_module_graph(&entry, &roots) {
                Ok(graph) => {
                    println!("Resolved {} module(s):", graph.modules.len());
                    for name in &graph.initialization_order {
                        if let Some(module) = graph.modules.get(name) {
                            println!("  {name} <- {}", module.dependencies.join(", "));
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(diagnostics) => {
                    for diagnostic in diagnostics {
                        eprintln!(
                            "{} [{}]: {}",
                            diagnostic.module, diagnostic.code, diagnostic.message
                        );
                    }
                    ExitCode::FAILURE
                }
            }
        }
        Some("classes") => {
            if args.len() != 2 {
                eprintln!("usage: hz classes <file.hz>");
                return ExitCode::from(2);
            }
            let path = Path::new(&args[1]);
            let source = match fs::read_to_string(path) {
                Ok(source) => source,
                Err(error) => {
                    eprintln!("hz classes: cannot read {}: {error}", path.display());
                    return ExitCode::FAILURE;
                }
            };
            match hertz_semantic::classes::analyze_class_declarations(&source) {
                Ok(classes) => {
                    println!("Validated {} class declaration(s):", classes.len());
                    for class in classes.values() {
                        println!("class {}:", class.name);
                        for field in class.fields.values() {
                            println!("  field {}: {}", field.name, field.ty);
                        }
                        for method in class.methods.values() {
                            let parameters = method
                                .parameters
                                .iter()
                                .map(|(name, ty)| format!("{name}: {ty}"))
                                .collect::<Vec<_>>()
                                .join(", ");
                            println!(
                                "  def {}({}) -> {}",
                                method.name, parameters, method.returns
                            );
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(diagnostics) => {
                    for diagnostic in diagnostics {
                        eprintln!(
                            "{} [{}]: {}",
                            diagnostic.class, diagnostic.code, diagnostic.message
                        );
                    }
                    ExitCode::FAILURE
                }
            }
        }
        Some("object") => {
            if args.len() < 2 {
                eprintln!("error: missing source file");
                usage();
                return ExitCode::from(2);
            }
            let source_path = Path::new(&args[1]);
            let source = match fs::read_to_string(source_path) {
                Ok(source) => source,
                Err(error) => {
                    eprintln!("hz: cannot read {}: {error}", source_path.display());
                    return ExitCode::FAILURE;
                }
            };
            let output_path = source_path.with_extension(if cfg!(windows) { "obj" } else { "o" });
            match hertz_codegen::compile_source_to_object(&source, &output_path) {
                Ok(()) => {
                    println!("Native object: {}", output_path.display());
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("hz: code generation failed: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("link") => {
            if args.len() < 2 {
                eprintln!("error: missing object file");
                usage();
                return ExitCode::from(2);
            }
            match link_object_file(Path::new(&args[1])) {
                Ok(path) => {
                    println!("Native executable: {}", path.display());
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("hz: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("compile") => {
            if args.len() < 2 {
                eprintln!("error: missing source file");
                usage();
                return ExitCode::from(2);
            }
            match build_native(Path::new(&args[1])) {
                Ok(path) => {
                    println!("Native executable: {}", path.display());
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("hz: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Some("run") => {
            if args.len() < 2 {
                eprintln!("error: missing source file");
                usage();
                return ExitCode::from(2);
            }
            let executable = match build_native(Path::new(&args[1])) {
                Ok(path) => path,
                Err(error) => {
                    eprintln!("hz: {error}");
                    return ExitCode::FAILURE;
                }
            };
            match Command::new(&executable).status() {
                Ok(status) => ExitCode::from(
                    u8::try_from(status.code().unwrap_or(1).clamp(0, 255)).unwrap_or(1),
                ),
                Err(error) => {
                    eprintln!("hz: cannot execute {}: {error}", executable.display());
                    ExitCode::FAILURE
                }
            }
        }
        Some(command) if is_planned_command(command) => {
            eprintln!("error: 'hz {command}' is planned but not implemented in this release");
            eprintln!("Run 'hz --help' to see implemented and planned commands.");
            ExitCode::from(3)
        }
        Some(command) => {
            eprintln!("error: unknown command '{command}'");
            eprintln!("Run 'hz --help' to see available commands.");
            ExitCode::from(2)
        }
    }
}
