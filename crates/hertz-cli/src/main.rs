use std::{
    env,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn python() -> String {
    env::var("HERTZ_PYTHON").unwrap_or_else(|_| {
        if cfg!(windows) {
            "python".to_owned()
        } else {
            "python3".to_owned()
        }
    })
}

fn helper_path() -> PathBuf {
    if let Ok(executable) = env::current_exe() {
        if let Some(directory) = executable.parent() {
            let bundled = directory.join("python_frontend.py");
            if bundled.is_file() {
                return bundled;
            }
        }
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("python_frontend.py")
}

fn invoke_frontend(args: &[String]) -> Result<i32, String> {
    let helper = helper_path();
    let output = Command::new(python())
        .arg(&helper)
        .args(args)
        .output()
        .map_err(|e| format!("cannot start Python 3.14 frontend: {e}"))?;
    if !output.stdout.is_empty() {
        print!("{}", String::from_utf8_lossy(&output.stdout));
    }
    if !output.stderr.is_empty() {
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
    }
    Ok(output.status.code().unwrap_or(1))
}

fn usage() {
    println!("Hertz {VERSION} — Python-syntax native compiler prototype");
    println!("Usage:");
    println!("  hertz parse <file.py|file.hz>    Parse complete Python 3.14 grammar");
    println!("  hertz check <file.py|file.hz>    Parse and statically check supported semantics");
    println!("  hertz compile <file.py|file.hz>  Produce a standalone native executable");
    println!("  hertz run <file.py|file.hz>      Compile, then execute the native artifact");
    println!("  hertz version");
    println!("  hertz status");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("version" | "--version" | "-V") => {
            println!("hertz {VERSION}");
            ExitCode::SUCCESS
        }
        Some("status") => {
            println!("Hertz {VERSION}");
            println!("Frontend: Python 3.14 AST parser (compiler-time dependency)");
            println!("Grammar mode: full selected Python 3.14 grammar parsing");
            println!("Native runtime: standalone generated executable; CPython not linked");
            println!(
                "Static compiler: supported subset only; unsupported constructs are diagnosed"
            );
            ExitCode::SUCCESS
        }
        Some("parse" | "check" | "compile" | "run") => {
            if args.len() < 2 {
                eprintln!("error: missing source file");
                usage();
                return ExitCode::from(2);
            }
            match invoke_frontend(&args) {
                Ok(0) => ExitCode::SUCCESS,
                Ok(code) => ExitCode::from(u8::try_from(code.clamp(1, 255)).unwrap_or(1)),
                Err(e) => {
                    eprintln!("hertz: {e}");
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
