use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Parse source using the Rust-native Ruff Python grammar frontend.
/// Parsing is independent from Python; semantic and native lowering are separate
/// stages with their own explicit implementation coverage.
fn parse_source(path: &Path) -> Result<(), String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("{}: cannot read source: {error}", path.display()))?;
    let parsed = hertz_parser::parse_source_diagnostics(&source, &path.display().to_string())
        .map_err(|items| {
            items
                .into_iter()
                .map(|item| item.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        })?;

    println!(
        "OK: Rust-native Python grammar syntax parsed; {} top-level statement(s).",
        parsed.top_level_statements
    );
    Ok(())
}

fn check_source(path: &Path) -> Result<(), String> {
    let source = fs::read_to_string(path)
        .map_err(|error| format!("{}: cannot read source: {error}", path.display()))?;
    let module = hertz_semantic::lower_source(&source).map_err(|diagnostics| {
        diagnostics
            .into_iter()
            .map(|diagnostic| {
                diagnostic
                    .into_shared(Some(&path.display().to_string()))
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    let checked = hertz_semantic::check_module(&module).map_err(|diagnostics| {
        diagnostics
            .into_iter()
            .map(|diagnostic| {
                diagnostic
                    .into_shared(Some(&path.display().to_string()))
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    println!(
        "OK: Rust-native semantic check passed; {} function(s) checked.",
        checked.functions.len()
    );
    Ok(())
}

fn build_native(source_path: &Path) -> Result<PathBuf, String> {
    let source_path = fs::canonicalize(source_path)
        .map_err(|error| format!("cannot resolve source path: {error}"))?;
    let source = fs::read_to_string(&source_path)
        .map_err(|error| format!("{}: cannot read source: {error}", source_path.display()))?;
    let object_path = source_path.with_extension(if cfg!(windows) {
        "hertz.obj"
    } else {
        "hertz.o"
    });
    let executable_path = source_path.with_extension(if cfg!(windows) {
        "hertz-bin.exe"
    } else {
        "hertz-bin"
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

fn usage() {
    println!("Hertz {VERSION} — Python-syntax native compiler prototype");
    println!("Usage:");
    println!("  hertz parse <file.py|file.hz>    Parse source with the Rust-native parser");
    println!(
        "  hertz check <file.py|file.hz>    Parse and statically check the Rust-supported subset"
    );
    println!("  hertz object <file.py|file.hz>   Produce a native object file with Cranelift");
    println!("  hertz link <file.o|file.obj>     Link a Hertz object into a native executable");
    println!("  hertz compile <file.py|file.hz>  Compile and link a native executable");
    println!("  hertz run <file.py|file.hz>      Compile, link and execute a native program");
    println!("  hertz version");
    println!("  hertz doctor");
    println!("  hertz status");
}

#[allow(clippy::too_many_lines)]
fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("version" | "--version" | "-V") => {
            println!("hertz {VERSION}");
            ExitCode::SUCCESS
        }
        Some("doctor") => match hertz_linker::check_environment() {
            Ok(summary) => {
                println!("{summary}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("hertz doctor: {error}");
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
            ExitCode::SUCCESS
        }
        Some("parse") => {
            if args.len() < 2 {
                eprintln!("error: missing source file");
                usage();
                return ExitCode::from(2);
            }
            match parse_source(Path::new(&args[1])) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("hertz: error: {error}");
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
            match check_source(Path::new(&args[1])) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("hertz: error: {error}");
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
                    eprintln!("hertz: cannot read {}: {error}", source_path.display());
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
                    eprintln!("hertz: code generation failed: {error}");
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
                    eprintln!("hertz: {error}");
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
                    eprintln!("hertz: {error}");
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
                    eprintln!("hertz: {error}");
                    return ExitCode::FAILURE;
                }
            };
            match Command::new(&executable).status() {
                Ok(status) => ExitCode::from(
                    u8::try_from(status.code().unwrap_or(1).clamp(0, 255)).unwrap_or(1),
                ),
                Err(error) => {
                    eprintln!("hertz: cannot execute {}: {error}", executable.display());
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            usage();
            ExitCode::SUCCESS
        }
    }
}
