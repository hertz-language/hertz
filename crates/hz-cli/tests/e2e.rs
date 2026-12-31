use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn hz() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_hz"))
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
        Command::new(hz()).arg(command).arg(&path).output().unwrap(),
        dir,
    )
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
))]
#[test]
fn compiles_and_runs_rust_native_program_without_python_or_c_compiler() {
    let source = "def add(left: int, right: int) -> int:\n    return left + right\n\ndef main() -> int:\n    answer: int = add(19, 23)\n    return answer\n";
    let dir = temp_dir();
    let path = dir.join("main.hz");
    fs::write(&path, source).unwrap();
    let mut command = Command::new(hz());
    command
        .arg("run")
        .arg(&path)
        .env_remove("HERTZ_PYTHON")
        .env_remove("CC");
    #[cfg(target_os = "linux")]
    command.env("PATH", "").env("HERTZ_LD", "/usr/bin/ld");
    let output = command.output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(42),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let artifact = if cfg!(windows) {
        dir.join("main.hz-bin.exe")
    } else {
        dir.join("main.hz-bin")
    };
    assert!(
        artifact.exists(),
        "expected native artifact at {}",
        artifact.display()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
))]
#[test]
fn compiles_and_runs_native_float_program() {
    let source = "def compute(left: float, right: float) -> float:\n    total: float = left + right\n    scaled: float = total * 2.0\n    return -scaled / 2.0\n\ndef main() -> int:\n    value: float = compute(1.25, 2.75)\n    if value == -4.0:\n        return 42\n    return 1\n";
    let dir = temp_dir();
    let path = dir.join("float.hz");
    fs::write(&path, source).unwrap();
    let mut command = Command::new(hz());
    command
        .arg("run")
        .arg(&path)
        .env_remove("HERTZ_PYTHON")
        .env_remove("CC");
    #[cfg(target_os = "linux")]
    command.env("PATH", "").env("HERTZ_LD", "/usr/bin/ld");
    let output = command.output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(42),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn doctor_reports_missing_native_linker_with_nonzero_exit() {
    let output = Command::new(hz())
        .arg("doctor")
        .env("HERTZ_LD", "/definitely/missing/hertz-linker")
        .output()
        .expect("run hz doctor");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cannot start GNU ld"), "{stderr}");
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
#[test]
fn doctor_reports_missing_windows_sdk_import_library() {
    let output = Command::new(hz())
        .arg("doctor")
        .env("HERTZ_KERNEL32_LIB", "Z:\\missing\\kernel32.lib")
        .output()
        .expect("run hz doctor");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("kernel32.lib"), "{stderr}");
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
fn check_accepts_class_declarations_but_rejects_instance_construction() {
    let source = "class Box:\n    balance: int\n\ndef main() -> int:\n    return 0\n";
    let (output, dir) = run_source(source, "check");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    fs::remove_dir_all(dir).unwrap();

    let source =
        "class Box:\n    balance: int\n\ndef main() -> int:\n    item: Box = Box()\n    return 0\n";
    let (output, dir) = run_source(source, "check");
    assert!(
        !output.status.success(),
        "instance construction remains unsupported"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reports_hertz_syntax_error_with_location() {
    let (output, dir) = run_source("def main(:\n    pass\n", "check");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("syntax error"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn parser_rejects_python_syntax_outside_the_hertz_profile() {
    let source = "def main(value: int) -> int:\n    match value:\n        case 1:\n            return 1\n    return 0\n";
    let (output, dir) = run_source(source, "parse");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("syntax error"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rust_native_parse_does_not_require_python_on_path() {
    let dir = temp_dir();
    let path = dir.join("main.hz");
    fs::write(
        &path,
        "def main() -> None:\n    print('Hertz parser is independent')\n",
    )
    .unwrap();

    let output = Command::new(hz())
        .arg("parse")
        .arg(&path)
        .env("PATH", "")
        .env_remove("HERTZ_PYTHON")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Hertz-owned Rust parser"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rust_native_check_does_not_require_python_on_path() {
    let dir = temp_dir();
    let path = dir.join("main.hz");
    fs::write(
        &path,
        "def add(a: int, b: int) -> int:\n    return a + b\n\ndef main() -> None:\n    result: int = add(20, 22)\n    print(str(result))\n",
    )
    .unwrap();

    let output = Command::new(hz())
        .arg("check")
        .arg(&path)
        .env("PATH", "")
        .env_remove("HERTZ_PYTHON")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Rust-native semantic check passed"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rust_native_object_command_compiles_without_python_or_c_compiler() {
    let dir = temp_dir();
    let path = dir.join("main.hz");
    fs::write(
        &path,
        "def main() -> int:\n    limit: int = 5\n    result: int = 0\n    if limit > 0:\n        result = limit\n    else:\n        result = 1\n    index: int = 0\n    while index < result:\n        index = index + 1\n    return index\n",
    )
    .unwrap();

    let output = Command::new(hz())
        .arg("object")
        .arg(&path)
        .env("PATH", "")
        .env_remove("HERTZ_PYTHON")
        .env_remove("CC")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let object_path = path.with_extension(if cfg!(windows) { "obj" } else { "o" });
    assert!(object_path.is_file(), "expected {}", object_path.display());
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
))]
#[test]
fn compile_command_emits_native_executable_without_python_or_c_compiler() {
    let dir = temp_dir();
    let path = dir.join("main.hz");
    fs::write(&path, "def main() -> int:\n    return 7\n").unwrap();

    let mut command = Command::new(hz());
    command
        .arg("compile")
        .arg(&path)
        .env_remove("HERTZ_PYTHON")
        .env_remove("CC");
    #[cfg(target_os = "linux")]
    command.env("PATH", "").env("HERTZ_LD", "/usr/bin/ld");
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let executable = dir.join(if cfg!(windows) {
        "main.hz-bin.exe"
    } else {
        "main.hz-bin"
    });
    assert!(executable.is_file());
    let execution = Command::new(executable)
        .status()
        .expect("run native executable");
    assert_eq!(execution.code(), Some(7));
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
))]
#[test]
fn link_command_links_cranelift_object_without_python_or_c_compiler() {
    let dir = temp_dir();
    let source = dir.join("main.hz");
    fs::write(&source, "def main() -> int:\n    return 42\n").unwrap();

    let object_output = Command::new(hz())
        .arg("object")
        .arg(&source)
        .env("PATH", "")
        .env_remove("HERTZ_PYTHON")
        .env_remove("CC")
        .output()
        .unwrap();
    assert!(
        object_output.status.success(),
        "{}",
        String::from_utf8_lossy(&object_output.stderr)
    );

    let object = dir.join(if cfg!(windows) { "main.obj" } else { "main.o" });
    let mut link_command = Command::new(hz());
    link_command
        .arg("link")
        .arg(&object)
        .env_remove("HERTZ_PYTHON")
        .env_remove("CC");
    #[cfg(target_os = "linux")]
    link_command.env("PATH", "").env("HERTZ_LD", "/usr/bin/ld");
    let link_output = link_command.output().unwrap();
    assert!(
        link_output.status.success(),
        "{}",
        String::from_utf8_lossy(&link_output.stderr)
    );

    let executable = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
    let execution = Command::new(executable)
        .status()
        .expect("run linked executable");
    assert_eq!(execution.code(), Some(42));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn help_uses_hz_and_documents_spectrum_commands_as_planned() {
    let output = Command::new(hz()).arg("--help").output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("hz parse"));
    assert!(stdout.contains("hz search"));
    assert!(stdout.contains("hz publish"));
    assert!(stdout.contains("not implemented yet"));
}

#[test]
fn spectrum_commands_are_reserved_but_not_misreported_as_implemented() {
    for command in [
        "init", "search", "info", "add", "remove", "install", "list", "update", "build", "publish",
    ] {
        let output = Command::new(hz()).arg(command).output().unwrap();
        assert_eq!(
            output.status.code(),
            Some(3),
            "planned command {command} must return exit code 3"
        );
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("planned but not implemented"),
            "planned command {command} must explain its status"
        );
    }
}

#[test]
fn unknown_cli_command_returns_exit_code_two() {
    let output = Command::new(hz()).arg("not-a-command").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown command"));
}

#[test]
fn parse_command_renders_source_excerpt_and_caret() {
    let (output, dir) = run_source("def main(:\n    pass\n", "parse");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.contains("1 | def main(:"), "{stderr}");
    assert!(stderr.contains('^'), "{stderr}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn parse_command_emits_json_diagnostics() {
    let dir = temp_dir();
    let path = dir.join("main.hz");
    fs::write(&path, "def main(:\n    pass\n").unwrap();
    let output = Command::new(hz())
        .arg("parse")
        .arg(&path)
        .arg("--format=json")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(stderr.starts_with(r#"[{"code":"HRT1001""#), "{stderr}");
    assert!(stderr.contains(r#""span":"#), "{stderr}");
    assert!(stderr.contains(r#""severity":"error""#), "{stderr}");
    fs::remove_dir_all(dir).unwrap();
}
