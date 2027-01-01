use serde_json::Value;
use std::{env, fs, path::Path, process::Command};

const RELEASE_API: &str = "https://api.github.com/repos/hertz-language/hertz/releases";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

struct ReleaseAsset {
    name: String,
    url: String,
}

struct Release {
    tag: String,
    assets: Vec<ReleaseAsset>,
}

fn fetch_release(version: Option<&str>) -> Result<Release, String> {
    let url = if let Some(version) = version {
        let normalized = version.strip_prefix('v').unwrap_or(version);
        if normalized.is_empty()
            || !normalized
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || ".-+".contains(character))
        {
            return Err("invalid version; expected a version such as 0.0.5".into());
        }
        format!("{RELEASE_API}/tags/v{normalized}")
    } else {
        format!("{RELEASE_API}/latest")
    };

    let output = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--retry",
            "3",
            "--header",
            "Accept: application/vnd.github+json",
            "--header",
            "User-Agent: hz-self-updater",
        ])
        .arg(url)
        .output()
        .map_err(|error| format!("cannot execute curl to check releases: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "GitHub release lookup failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    let value: Value = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("GitHub returned invalid release metadata: {error}"))?;
    let tag = value
        .get("tag_name")
        .and_then(Value::as_str)
        .ok_or_else(|| "release metadata has no tag_name".to_owned())?
        .to_owned();
    let assets = value
        .get("assets")
        .and_then(Value::as_array)
        .ok_or_else(|| "release metadata has no assets list".to_owned())?
        .iter()
        .map(|asset| {
            let name = asset
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| "release asset has no name".to_owned())?;
            let url = asset
                .get("browser_download_url")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("release asset {name} has no download URL"))?;
            Ok(ReleaseAsset {
                name: name.to_owned(),
                url: url.to_owned(),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(Release { tag, assets })
}

fn compare_versions(left: &str, right: &str) -> Result<std::cmp::Ordering, String> {
    use std::cmp::Ordering;

    fn parts(version: &str) -> Result<(Vec<u64>, Option<&str>), String> {
        let version = version.strip_prefix('v').unwrap_or(version);
        let (core, prerelease) = version
            .split_once('-')
            .map_or((version, None), |(core, pre)| (core, Some(pre)));
        let core = core.split('+').next().unwrap_or(core);
        let numbers = core
            .split('.')
            .map(|part| {
                part.parse::<u64>()
                    .map_err(|_| format!("invalid semantic version '{version}'"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if numbers.is_empty() {
            return Err(format!("invalid semantic version '{version}'"));
        }
        Ok((numbers, prerelease))
    }

    let (left_numbers, left_pre) = parts(left)?;
    let (right_numbers, right_pre) = parts(right)?;
    for index in 0..left_numbers.len().max(right_numbers.len()) {
        let left_part = left_numbers.get(index).copied().unwrap_or(0);
        let right_part = right_numbers.get(index).copied().unwrap_or(0);
        match left_part.cmp(&right_part) {
            Ordering::Equal => {}
            ordering => return Ok(ordering),
        }
    }
    Ok(match (left_pre, right_pre) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(left), Some(right)) => left.cmp(right),
    })
}

fn asset_names() -> Result<(&'static str, &'static str, &'static str), String> {
    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
    {
        return Ok((
            "hz-linux-x86_64.tar.gz",
            "hz-linux-x86_64.tar.gz.sha256",
            "hz",
        ));
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "musl"))]
    {
        return Ok((
            "hz-linux-x86_64-musl.tar.gz",
            "hz-linux-x86_64-musl.tar.gz.sha256",
            "hz",
        ));
    }
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        return Ok((
            "hz-windows-x86_64.zip",
            "hz-windows-x86_64.zip.sha256",
            "hz.exe",
        ));
    }
    #[allow(unreachable_code)]
    Err(format!(
        "self-update is not available for {}-{}; install a supported release manually",
        env::consts::OS,
        env::consts::ARCH
    ))
}

fn find_asset<'a>(release: &'a Release, name: &str) -> Result<&'a str, String> {
    release
        .assets
        .iter()
        .find(|asset| asset.name == name)
        .map(|asset| asset.url.as_str())
        .ok_or_else(|| {
            format!(
                "release {} does not contain required asset {name}",
                release.tag
            )
        })
}

fn download(url: &str, destination: &Path) -> Result<(), String> {
    let output = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--retry",
            "3",
            "--output",
        ])
        .arg(destination)
        .arg(url)
        .output()
        .map_err(|error| format!("cannot execute curl to download release asset: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "download failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(())
}

fn sha256(path: &Path) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("certutil.exe")
            .arg("-hashfile")
            .arg(path)
            .arg("SHA256")
            .output()
            .map_err(|error| format!("cannot execute certutil to verify SHA-256: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "SHA-256 verification failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        parse_certutil_sha256(&String::from_utf8_lossy(&output.stdout))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let path = path.to_string_lossy();
        let output = Command::new("sha256sum")
            .arg(&*path)
            .output()
            .map_err(|error| format!("cannot execute sha256sum: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "sha256sum failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        String::from_utf8_lossy(&output.stdout)
            .split_whitespace()
            .next()
            .map(str::to_ascii_lowercase)
            .ok_or_else(|| "sha256sum returned an empty digest".to_owned())
    }
}

#[cfg(any(target_os = "windows", test))]
fn parse_certutil_sha256(output: &str) -> Result<String, String> {
    output
        .lines()
        .map(|line| {
            line.chars()
                .filter(char::is_ascii_hexdigit)
                .collect::<String>()
                .to_ascii_lowercase()
        })
        .find(|digest| digest.len() == 64)
        .ok_or_else(|| "certutil did not return a 64-character SHA-256 digest".to_owned())
}

fn verify_checksum(archive: &Path, checksum: &Path) -> Result<(), String> {
    let expected = fs::read_to_string(checksum)
        .map_err(|error| format!("cannot read release checksum: {error}"))?
        .split_whitespace()
        .next()
        .ok_or_else(|| "release checksum file is empty".to_owned())?
        .to_ascii_lowercase();
    let actual = sha256(archive)?;
    if expected != actual {
        return Err(format!(
            "SHA-256 mismatch: expected {expected}, downloaded {actual}; refusing to install"
        ));
    }
    Ok(())
}

fn extract_archive(archive: &Path, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|error| format!("cannot create extraction directory: {error}"))?;
    #[cfg(target_os = "windows")]
    {
        let archive = archive.to_string_lossy().replace('\'', "''");
        let destination = destination.to_string_lossy().replace('\'', "''");
        let script = format!(
            "Expand-Archive -LiteralPath '{archive}' -DestinationPath '{destination}' -Force"
        );
        let output = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            .map_err(|error| format!("cannot execute PowerShell to extract update: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "archive extraction failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let output = Command::new("tar")
            .arg("-xzf")
            .arg(archive)
            .arg("-C")
            .arg(destination)
            .output()
            .map_err(|error| format!("cannot execute tar to extract update: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "archive extraction failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(())
    }
}

fn validate_binary(binary: &Path, expected_version: &str) -> Result<(), String> {
    let output = Command::new(binary)
        .arg("--version")
        .output()
        .map_err(|error| format!("downloaded compiler cannot be executed: {error}"))?;
    if !output.status.success() {
        return Err("downloaded compiler failed its version smoke test".into());
    }
    let reported = String::from_utf8_lossy(&output.stdout);
    let normalized = expected_version
        .strip_prefix('v')
        .unwrap_or(expected_version);
    if !reported.contains(normalized) {
        return Err(format!(
            "downloaded binary reports unexpected version: {}",
            reported.trim()
        ));
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn install_binary(binary: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let current =
        env::current_exe().map_err(|error| format!("cannot locate current hz binary: {error}"))?;
    let parent = current
        .parent()
        .ok_or_else(|| "current hz binary has no parent directory".to_owned())?;
    let replacement = parent.join(format!(".hz-update-{}", std::process::id()));
    let backup = parent.join(format!(".hz-backup-{}", std::process::id()));
    fs::copy(binary, &replacement).map_err(|error| format!("cannot stage update beside {}: {error}; check write permissions or reinstall into a user-writable directory", current.display()))?;
    fs::set_permissions(&replacement, fs::Permissions::from_mode(0o755))
        .map_err(|error| format!("cannot set executable permissions: {error}"))?;
    fs::rename(&current, &backup).map_err(|error| {
        let _ = fs::remove_file(&replacement);
        format!("cannot move the existing hz binary into a rollback backup: {error}")
    })?;
    if let Err(error) = fs::rename(&replacement, &current) {
        let rollback = fs::rename(&backup, &current);
        let _ = fs::remove_file(&replacement);
        return Err(match rollback {
            Ok(()) => format!("cannot install update; previous binary restored: {error}"),
            Err(rollback_error) => format!(
                "update failed ({error}) and rollback failed ({rollback_error}); backup remains at {}",
                backup.display()
            ),
        });
    }
    fs::remove_file(&backup)
        .map_err(|error| format!("updated hz, but could not remove rollback backup: {error}"))?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn install_binary(binary: &Path, temp_root: &Path) -> Result<(), String> {
    let current =
        env::current_exe().map_err(|error| format!("cannot locate current hz binary: {error}"))?;
    let script_path = temp_root.join("apply-hz-update.ps1");
    let quote = |path: &Path| path.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$ErrorActionPreference = 'Stop'\n$target = '{}'\n$source = '{}'\n$root = '{}'\n$waitPid = {}\nwhile (Get-Process -Id $waitPid -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 200 }}\n$backup = $target + '.hz-backup'\nif (Test-Path -LiteralPath $backup) {{ Remove-Item -LiteralPath $backup -Force }}\nMove-Item -LiteralPath $target -Destination $backup\ntry {{ Move-Item -LiteralPath $source -Destination $target; Remove-Item -LiteralPath $backup -Force }} catch {{ if (Test-Path -LiteralPath $backup) {{ Move-Item -LiteralPath $backup -Destination $target }}; throw }}\nRemove-Item -LiteralPath $root -Recurse -Force\n",
        quote(&current),
        quote(binary),
        quote(temp_root),
        std::process::id()
    );
    fs::write(&script_path, script)
        .map_err(|error| format!("cannot stage Windows update helper: {error}"))?;
    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(&script_path)
        .spawn()
        .map_err(|error| format!("cannot start Windows update helper: {error}"))?;
    Ok(())
}

pub fn run(args: &[String]) -> Result<(), String> {
    let mut check_only = false;
    let mut requested_version = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => check_only = true,
            "--version" => {
                index += 1;
                requested_version = Some(
                    args.get(index)
                        .ok_or_else(|| "--version requires a version value".to_owned())?
                        .as_str(),
                );
            }
            unknown => return Err(format!("unknown option '{unknown}'")),
        }
        index += 1;
    }

    let release = fetch_release(requested_version)?;
    let available = release.tag.strip_prefix('v').unwrap_or(&release.tag);
    println!("Installed Hertz CLI: {CURRENT_VERSION}");
    println!("Available Hertz CLI: {available}");
    let version_order = compare_versions(available, CURRENT_VERSION)?;
    if version_order == std::cmp::Ordering::Equal {
        println!("hz is already up to date.");
        return Ok(());
    }
    if requested_version.is_none() && version_order == std::cmp::Ordering::Less {
        println!(
            "The installed CLI is newer than the latest stable release; no downgrade was performed."
        );
        return Ok(());
    }
    let (archive_name, checksum_name, binary_name) = asset_names()?;
    if check_only {
        println!("Update available. Run 'hz self-update' to install it.");
        return Ok(());
    }

    let archive_url = find_asset(&release, archive_name)?;
    let checksum_url = find_asset(&release, checksum_name)?;
    let temp_root = env::temp_dir().join(format!("hz-update-{}", std::process::id()));
    if temp_root.exists() {
        fs::remove_dir_all(&temp_root)
            .map_err(|error| format!("cannot clear previous update staging directory: {error}"))?;
    }
    fs::create_dir_all(&temp_root)
        .map_err(|error| format!("cannot create update staging directory: {error}"))?;
    let archive = temp_root.join(archive_name);
    let checksum = temp_root.join(checksum_name);
    download(archive_url, &archive)?;
    download(checksum_url, &checksum)?;
    verify_checksum(&archive, &checksum)?;

    let extracted = temp_root.join("extracted");
    extract_archive(&archive, &extracted)?;
    let binary = extracted.join(binary_name);
    if !binary.is_file() {
        return Err(format!(
            "release archive did not contain expected binary {binary_name}"
        ));
    }
    validate_binary(&binary, &release.tag)?;

    #[cfg(target_os = "windows")]
    {
        install_binary(&binary, &temp_root)?;
        println!("Update staged. It will be applied after this hz process exits.");
    }
    #[cfg(not(target_os = "windows"))]
    {
        install_binary(&binary)?;
        fs::remove_dir_all(&temp_root)
            .map_err(|error| format!("updated hz, but could not remove staging files: {error}"))?;
        println!("Updated hz to {available}.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{asset_names, compare_versions};
    use std::cmp::Ordering;

    #[test]
    fn stable_version_comparison_prevents_automatic_downgrades() {
        assert_eq!(compare_versions("0.0.4", "0.0.5").unwrap(), Ordering::Less);
        assert_eq!(
            compare_versions("0.0.6", "0.0.5").unwrap(),
            Ordering::Greater
        );
        assert_eq!(compare_versions("0.0.5", "0.0.5").unwrap(), Ordering::Equal);
        assert_eq!(
            compare_versions("0.0.5-rc.1", "0.0.5").unwrap(),
            Ordering::Less
        );
    }

    #[test]
    fn parses_certutil_sha256_output_with_spaced_hex_bytes() {
        let output = "SHA256 hash of file:\nAA BB CC DD EE FF 00 11 22 33 44 55 66 77 88 99 AA BB CC DD EE FF 00 11 22 33 44 55 66 77 88 99\nCertUtil: -hashfile command completed successfully.\n";
        let parsed = super::parse_certutil_sha256(output).expect("certutil digest");
        assert_eq!(parsed.len(), 64);
        assert!(
            parsed
                .chars()
                .all(|character| character.is_ascii_hexdigit())
        );
    }

    #[test]
    fn checksum_verification_rejects_modified_archives() {
        let root = std::env::temp_dir().join(format!("hz-updater-test-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("test directory");
        let archive = root.join("artifact.bin");
        let checksum = root.join("artifact.bin.sha256");
        std::fs::write(&archive, b"trusted artifact").expect("write test archive");
        let digest = super::sha256(&archive).expect("calculate checksum");
        std::fs::write(&checksum, format!("{digest}  artifact.bin\n")).expect("write checksum");
        assert!(super::verify_checksum(&archive, &checksum).is_ok());

        std::fs::write(&archive, b"modified artifact").expect("modify test archive");
        assert!(super::verify_checksum(&archive, &checksum).is_err());
        std::fs::remove_dir_all(root).expect("remove test directory");
    }

    #[test]
    fn current_release_target_has_a_known_archive_contract() {
        let (archive, checksum, binary) = asset_names().expect("supported CI target");
        assert!(archive.starts_with("hz-"));
        assert!(checksum.ends_with(".sha256"));
        assert!(binary == "hz" || binary == "hz.exe");
    }
}
