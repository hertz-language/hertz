use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn hertz() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_hertz"))
}

fn temp_dir() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("hertz-e2e-{nonce}"));
    fs::create_dir_all(&path).unwrap();
    path
}

fn run_source(source: &str, command: &str) -> (std::process::Output, PathBuf) {
    let dir = temp_dir();
    let path = dir.join("main.hz");
    fs::write(&path, source).unwrap();
    (
        Command::new(hertz())
            .arg(command)
            .arg(&path)
            .output()
            .unwrap(),
        dir,
    )
}

#[test]
fn compiles_and_runs_python_syntax_to_native_executable() {
    let source = "def add(left: int, right: int) -> int:\n    return left + right\n\ndef main() -> None:\n    answer: int = add(19, 23)\n    print(str(answer))\n";
    let (output, dir) = run_source(source, "run");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("42"));
    assert!(dir.join("main.hertz-bin").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rejects_wrong_argument_type_before_native_codegen() {
    let source = "def add(left: int, right: int) -> int:\n    return left + right\n\ndef main() -> None:\n    print(str(add(\"wrong\", 2)))\n";
    let (output, dir) = run_source(source, "check");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("expects int"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn parser_accepts_python_grammar_but_reports_unsupported_semantics() {
    let source = "@decorator\ndef example(value: int = 1) -> int:\n    match value:\n        case 0:\n            return 0\n        case _:\n            return value\n\ndef main() -> None:\n    pass\n";
    let (output, dir) = run_source(source, "check");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("syntax error"), "{stderr}");
    assert!(!output.status.success());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reports_python_syntax_error_with_location() {
    let (output, dir) = run_source("def main(:\n    pass\n", "check");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("syntax error"));
    fs::remove_dir_all(dir).unwrap();
}
