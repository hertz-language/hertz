use std::env;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let command = env::args().nth(1).unwrap_or_else(|| "help".to_owned());
    match command.as_str() {
        "version" | "--version" | "-V" => {
            println!("hertz {VERSION}");
            ExitCode::SUCCESS
        }
        "status" => {
            println!("Hertz {VERSION}: experimental specification/prototype");
            println!("Implemented: Rust workspace scaffold and status CLI.");
            println!(
                "Not implemented: parser, type checker, IR, native backend, runtime, HME, extension loader."
            );
            println!(
                "Runtime policy: no CPython embedding, linking, bundling, invocation, or fallback."
            );
            ExitCode::SUCCESS
        }
        "help" | "--help" | "-h" => {
            println!("Hertz {VERSION} — experimental specification/prototype");
            println!("Commands: version, status, help");
            println!("Compiler functionality is not implemented in this release.");
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("error: unknown command '{other}'");
            eprintln!("Compiler functionality is not implemented yet. Run 'hertz help'.");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_the_initial_prototype_version() {
        assert_eq!(env!("CARGO_PKG_VERSION"), "0.0.1");
    }
}
