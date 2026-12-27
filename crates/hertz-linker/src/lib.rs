//! Platform linker integration for Hertz native object files.
//!
//! The first implementation supports Linux `x86_64` with GNU binutils and the
//! glibc development startup objects. Other targets fail explicitly.

use std::path::{Path, PathBuf};
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use std::process::Command;

#[derive(Debug)]
pub enum LinkError {
    UnsupportedTarget {
        os: &'static str,
        arch: &'static str,
    },
    ToolUnavailable(String),
    MissingSystemFile(PathBuf),
    Failed(String),
    Io(std::io::Error),
}
impl std::fmt::Display for LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedTarget { os, arch } => {
                write!(f, "native linking is not implemented for {os}/{arch}")
            }
            Self::ToolUnavailable(message) | Self::Failed(message) => f.write_str(message),
            Self::MissingSystemFile(path) => write!(
                f,
                "required system linker file not found: {}",
                path.display()
            ),
            Self::Io(error) => write!(f, "{error}"),
        }
    }
}
impl std::error::Error for LinkError {}
impl From<std::io::Error> for LinkError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

/// Link a Hertz object into a native executable using the host platform linker.
///
/// # Errors
/// Returns an error for unsupported targets, missing linker/CRT files, linker
/// failures, or filesystem errors.
pub fn link_object(object: &Path, output: &Path) -> Result<(), LinkError> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        link_linux_x86_64(object, output)
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    {
        let _ = (object, output);
        Err(LinkError::UnsupportedTarget {
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
        })
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn link_linux_x86_64(object: &Path, output: &Path) -> Result<(), LinkError> {
    if !object.is_file() {
        return Err(LinkError::MissingSystemFile(object.to_path_buf()));
    }
    let linker = std::env::var_os("HERTZ_LD").unwrap_or_else(|| "ld".into());
    let crt_dir_candidates = [
        PathBuf::from("/usr/lib/x86_64-linux-gnu"),
        PathBuf::from("/usr/lib64"),
        PathBuf::from("/usr/lib"),
    ];
    let crt_dir = crt_dir_candidates.iter().find(|directory| {
        directory.join("Scrt1.o").is_file()
            && directory.join("crti.o").is_file()
            && directory.join("crtn.o").is_file()
            && directory.join("libc.so").is_file()
    }).ok_or_else(|| LinkError::ToolUnavailable(
        "glibc development startup objects were not found; install the platform libc development package (for Ubuntu: libc6-dev)".into()
    ))?;

    let dynamic_loader = [
        PathBuf::from("/lib64/ld-linux-x86-64.so.2"),
        PathBuf::from("/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2"),
    ]
    .into_iter()
    .find(|path| path.is_file())
    .ok_or_else(|| {
        LinkError::ToolUnavailable("the glibc x86_64 dynamic loader was not found".into())
    })?;

    let result = Command::new(&linker)
        .arg("-pie")
        .arg("-dynamic-linker")
        .arg(dynamic_loader)
        .arg("-z")
        .arg("relro")
        .arg("-z")
        .arg("now")
        .arg("-z")
        .arg("noexecstack")
        .arg("--build-id=sha1")
        .arg("-o")
        .arg(output)
        .arg(crt_dir.join("Scrt1.o"))
        .arg(crt_dir.join("crti.o"))
        .arg(object)
        .arg("-L")
        .arg(crt_dir)
        .arg("-lc")
        .arg(crt_dir.join("crtn.o"))
        .output()
        .map_err(|error| LinkError::ToolUnavailable(format!("cannot start GNU ld: {error}")))?;

    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(LinkError::Failed(format!(
            "GNU ld failed: {}",
            stderr.trim()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::link_object;
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    use std::os::unix::fs::PermissionsExt;
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    use std::path::Path;
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    use std::process::Command;

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    #[test]
    fn links_and_runs_native_hertz_object_without_a_c_compiler() {
        let source = r"def main() -> int:
    result: int = 40
    if result > 0:
        result = result + 2
    else:
        result = 1
    return result
";
        let directory = tempfile::tempdir().expect("tempdir");
        let object = directory.path().join("main.o");
        let executable = directory.path().join("main");
        hertz_codegen::compile_source_to_object(source, &object).expect("Cranelift object");
        link_object(&object, &executable).expect("native link");
        let metadata = std::fs::metadata(&executable).expect("executable metadata");
        assert_ne!(metadata.permissions().mode() & 0o111, 0);
        let output = Command::new(&executable)
            .output()
            .expect("run native binary");
        assert_eq!(output.status.code(), Some(42));
    }

    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    #[test]
    fn unsupported_target_is_explicit() {
        let error = link_object(Path::new("unused.o"), Path::new("unused"))
            .expect_err("target must be explicitly unsupported");
        assert!(error.to_string().contains("not implemented"));
    }
}
