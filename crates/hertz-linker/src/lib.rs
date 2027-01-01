//! Platform linker integration for Hertz native object files.
//!
//! Supports Linux `x86_64` with GNU binutils/glibc CRT and Windows `x86_64`
//! with the MSVC linker plus the Windows SDK import library. Other targets fail explicitly.

use std::path::{Path, PathBuf};
#[cfg(any(
    all(target_os = "linux", target_arch = "x86_64"),
    all(target_os = "windows", target_arch = "x86_64")
))]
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

/// Validate the host native-linker prerequisites and return a diagnostic summary.
///
/// # Errors
/// Returns an error if the platform linker, CRT objects, dynamic loader or SDK
/// import library required by the current target cannot be located.
pub fn check_environment() -> Result<String, LinkError> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let linker = std::env::var_os("HERTZ_LD").unwrap_or_else(|| "ld".into());
        let version = Command::new(&linker)
            .arg("--version")
            .output()
            .map_err(|error| LinkError::ToolUnavailable(format!("cannot start GNU ld: {error}")))?;
        if !version.status.success() {
            return Err(LinkError::ToolUnavailable(
                "GNU ld did not report a usable version".into(),
            ));
        }
        let crt_dir = [
            PathBuf::from("/usr/lib/x86_64-linux-gnu"),
            PathBuf::from("/usr/lib64"),
            PathBuf::from("/usr/lib"),
        ]
        .into_iter()
        .find(|directory| {
            directory.join("Scrt1.o").is_file()
                && directory.join("crti.o").is_file()
                && directory.join("crtn.o").is_file()
                && directory.join("libc.so").is_file()
        })
        .ok_or_else(|| {
            LinkError::ToolUnavailable(
                "glibc development startup objects not found; install binutils and libc6-dev"
                    .into(),
            )
        })?;
        let loader = [
            PathBuf::from("/lib64/ld-linux-x86-64.so.2"),
            PathBuf::from("/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2"),
        ]
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            LinkError::ToolUnavailable("glibc x86_64 dynamic loader not found".into())
        })?;
        Ok(format!(
            "Linux x86_64 linker ready\nGNU ld: {}\nglibc CRT: {}\nDynamic loader: {}",
            linker.to_string_lossy(),
            crt_dir.display(),
            loader.display()
        ))
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        let linker = std::env::var_os("HERTZ_LINKER").unwrap_or_else(|| "link.exe".into());
        let version = Command::new(&linker).arg("/?").output().map_err(|error| {
            LinkError::ToolUnavailable(format!("cannot start MSVC linker: {error}"))
        })?;
        // `link.exe /?` prints its banner/help and commonly exits with status 1.
        // Verify the tool identity from its output instead of treating that
        // documented help exit code as a linker failure.
        let banner = format!(
            "{}{}",
            String::from_utf8_lossy(&version.stdout),
            String::from_utf8_lossy(&version.stderr)
        );
        if !banner.to_ascii_lowercase().contains("microsoft") {
            return Err(LinkError::ToolUnavailable(format!(
                "the selected executable did not identify itself as the Microsoft linker: {}",
                banner.trim()
            )));
        }
        let kernel32 = find_kernel32_import_library()?;
        Ok(format!(
            "Windows x86_64 linker ready\nMSVC linker: {}\nWindows SDK import library: {}",
            linker.to_string_lossy(),
            kernel32.display()
        ))
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64")
    )))]
    {
        Err(LinkError::UnsupportedTarget {
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
        })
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
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        link_windows_msvc(object, output)
    }
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64")
    )))]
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

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn find_kernel32_import_library() -> Result<PathBuf, LinkError> {
    if let Some(path) = std::env::var_os("HERTZ_KERNEL32_LIB").map(PathBuf::from) {
        if path.is_file() {
            return Ok(path);
        }
        return Err(LinkError::MissingSystemFile(path));
    }

    let sdk_root = std::env::var_os("WindowsSdkDir")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("ProgramFiles(x86)")
                .map(|program_files| PathBuf::from(program_files).join("Windows Kits").join("10"))
        })
        .ok_or_else(|| {
            LinkError::ToolUnavailable(
                "Windows SDK not found; install the Windows 10/11 SDK or set HERTZ_KERNEL32_LIB"
                    .into(),
            )
        })?;
    let lib_root = sdk_root.join("Lib");

    if let Some(version) = std::env::var_os("WindowsSDKVersion") {
        let version = version
            .to_string_lossy()
            .trim_end_matches(['\\', '/'])
            .to_owned();
        let candidate = lib_root
            .join(version)
            .join("um")
            .join("x64")
            .join("kernel32.lib");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }

    let mut candidates = std::fs::read_dir(&lib_root)
        .map_err(|error| {
            LinkError::ToolUnavailable(format!(
                "cannot inspect Windows SDK libraries at {}: {error}",
                lib_root.display()
            ))
        })?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect::<Vec<_>>();
    candidates.sort();
    for version in candidates.into_iter().rev() {
        let candidate = version.join("um").join("x64").join("kernel32.lib");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(LinkError::ToolUnavailable(format!(
        "kernel32.lib was not found under {}; install the Windows SDK or set HERTZ_KERNEL32_LIB",
        lib_root.display()
    )))
}

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn link_windows_msvc(object: &Path, output: &Path) -> Result<(), LinkError> {
    if !object.is_file() {
        return Err(LinkError::MissingSystemFile(object.to_path_buf()));
    }
    let linker = std::env::var_os("HERTZ_LINKER").unwrap_or_else(|| "link.exe".into());
    let kernel32 = find_kernel32_import_library()?;
    let result = Command::new(&linker)
        .arg("/NOLOGO")
        .arg("/SUBSYSTEM:CONSOLE")
        .arg("/ENTRY:mainCRTStartup")
        .arg("/NODEFAULTLIB")
        .arg("/MACHINE:X64")
        .arg("/DYNAMICBASE")
        .arg("/NXCOMPAT")
        .arg("/INCREMENTAL:NO")
        .arg(format!("/OUT:{}", output.display()))
        .arg(object)
        .arg(kernel32)
        .output()
        .map_err(|error| {
            LinkError::ToolUnavailable(format!("cannot start MSVC linker: {error}"))
        })?;
    if !result.status.success() {
        let stdout = String::from_utf8_lossy(&result.stdout);
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(LinkError::Failed(format!(
            "MSVC linker failed: {}{}",
            stdout.trim(),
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
    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64")
    )))]
    use std::path::Path;
    #[cfg(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64")
    ))]
    use std::process::Command;

    #[test]
    fn rejects_missing_object_file_before_invoking_platform_linker() {
        let directory = tempfile::tempdir().expect("tempdir");
        let object = directory.path().join("missing.o");
        let output = directory.path().join("program");
        let error = link_object(&object, &output).expect_err("missing object must be rejected");
        assert!(error.to_string().contains("missing.o"));
        assert!(!output.exists());
    }

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    #[test]
    fn reports_linux_linker_environment() {
        let summary = super::check_environment().expect("Linux linker environment");
        assert!(summary.contains("GNU ld"));
        assert!(summary.contains("glibc CRT"));
    }

    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    #[test]
    fn reports_windows_linker_environment() {
        let summary = super::check_environment().expect("Windows linker environment");
        assert!(summary.contains("MSVC linker"));
        assert!(summary.contains("kernel32.lib"));
    }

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

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    #[test]
    fn links_and_runs_native_float_arithmetic_and_comparisons() {
        let source = "def compute(left: float, right: float) -> float:\n    total: float = left + right\n    scaled: float = total * 2.0\n    return -scaled / 2.0\n\ndef main() -> int:\n    value: float = compute(1.25, 2.75)\n    if value == -4.0:\n        return 42\n    return 1\n";
        let directory = tempfile::tempdir().expect("tempdir");
        let object = directory.path().join("float.o");
        let executable = directory.path().join("float");
        hertz_codegen::compile_source_to_object(source, &object).expect("Cranelift float object");
        link_object(&object, &executable).expect("native float link");
        let output = Command::new(&executable)
            .output()
            .expect("run native float binary");
        assert_eq!(output.status.code(), Some(42));
    }

    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    #[test]
    fn links_and_runs_native_hertz_object_on_windows() {
        let source = "def main() -> int:\n    return 42\n";
        let directory = tempfile::tempdir().expect("tempdir");
        let object = directory.path().join("main.obj");
        let executable = directory.path().join("main.exe");
        hertz_codegen::compile_source_to_object(source, &object).expect("Cranelift object");
        link_object(&object, &executable).expect("MSVC native link");
        let output = Command::new(&executable)
            .output()
            .expect("run native binary");
        assert_eq!(output.status.code(), Some(42));
    }

    #[cfg(not(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "x86_64")
    )))]
    #[test]
    fn unsupported_target_is_explicit() {
        let error = link_object(Path::new("unused.o"), Path::new("unused"))
            .expect_err("target must be explicitly unsupported");
        assert!(error.to_string().contains("not implemented"));
    }
}
