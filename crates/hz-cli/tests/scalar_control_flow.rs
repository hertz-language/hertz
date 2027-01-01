use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn binary() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_hz"))
}

fn fixture_dir() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("hertz-control-flow-{nonce}"));
    fs::create_dir_all(&path).unwrap();
    path
}

#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
))]
#[test]
fn if_else_loop_and_integer_operations_execute_to_expected_exit_code() {
    let source = "def main() -> int:\n    count: int = 0\n    while count < 3:\n        count = count + 1\n    if count == 3:\n        return 42\n    else:\n        return 1\n";
    let dir = fixture_dir();
    let path = dir.join("control_flow.hz");
    fs::write(&path, source).unwrap();
    let mut command = Command::new(binary());
    command.arg("run").arg(&path);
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

#[test]
fn scalar_control_flow_example_is_accepted_by_parser_and_semantic_checker() {
    let source = "def compute(value: int) -> int:\n    if value > 0:\n        return value\n    else:\n        return 0\n";
    let dir = fixture_dir();
    let path = dir.join("example.hz");
    fs::write(&path, source).unwrap();
    for subcommand in ["parse", "check"] {
        let output = Command::new(binary())
            .arg(subcommand)
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{subcommand}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    fs::remove_dir_all(dir).unwrap();
}
