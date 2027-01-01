use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

const EXPECTED_STDLIB_MODULES: &[&str] = &[
    "builtins",
    "types",
    "typing",
    "enum",
    "dataclasses",
    "collections",
    "array",
    "heapq",
    "bisect",
    "queue",
    "string",
    "re",
    "textwrap",
    "unicodedata",
    "math",
    "cmath",
    "decimal",
    "fractions",
    "statistics",
    "random",
    "os",
    "sys",
    "pathlib",
    "io",
    "shutil",
    "glob",
    "tempfile",
    "json",
    "csv",
    "tomllib",
    "pickle",
    "time",
    "datetime",
    "calendar",
    "zoneinfo",
    "socket",
    "ssl",
    "http",
    "urllib",
    "email",
    "threading",
    "multiprocessing",
    "concurrent",
    "asyncio",
    "logging",
    "unittest",
    "traceback",
    "inspect",
    "argparse",
    "subprocess",
];

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn valid_iso_date(value: &str) -> bool {
    let mut parts = value.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<u32>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    if year == 0 || !(1..=12).contains(&month) {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=days).contains(&day)
}

fn changelog_versions_and_errors(text: &str, tag: Option<&str>) -> (BTreeSet<String>, Vec<String>) {
    let mut versions = BTreeSet::new();
    let mut errors = Vec::new();
    let lines: Vec<&str> = text.lines().collect();

    for (index, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("## [") else {
            continue;
        };
        let Some((version, date)) = rest.split_once("] — ") else {
            errors.push(format!("malformed changelog release heading: {line}"));
            continue;
        };
        if version.split('.').count() != 3
            || version
                .split('.')
                .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
        {
            errors.push(format!(
                "invalid semantic version in changelog heading: {version}"
            ));
        }
        if !versions.insert(version.to_owned()) {
            errors.push(format!("duplicate changelog release version: {version}"));
        }
        if !valid_iso_date(date) {
            errors.push(format!("invalid release date for {version}: {date}"));
        }

        let section_end = lines[index + 1..]
            .iter()
            .position(|candidate| candidate.starts_with("## "))
            .map_or(lines.len(), |offset| index + 1 + offset);
        let section = &lines[index + 1..section_end];
        let has_category = section.iter().any(|candidate| {
            matches!(
                *candidate,
                "### Added"
                    | "### Changed"
                    | "### Fixed"
                    | "### Breaking Changes"
                    | "### Limitations"
                    | "### Release Status"
            )
        });
        if !has_category {
            errors.push(format!(
                "release {version} must contain at least one recognized ### section"
            ));
        }
    }

    if versions.is_empty() {
        errors.push(
            "CHANGELOG.md has no release headings in the required format: ## [X.Y.Z] — YYYY-MM-DD"
                .to_owned(),
        );
    }

    if let Some(tag) = tag {
        let version = tag.strip_prefix('v').unwrap_or(tag);
        if version.split('.').count() != 3
            || version
                .split('.')
                .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
        {
            errors.push(format!(
                "release tag must use vX.Y.Z semantic version form, got: {tag}"
            ));
        } else if !versions.contains(version) {
            errors.push(format!(
                "release tag {tag} has no matching CHANGELOG.md entry"
            ));
        }
    }

    (versions, errors)
}

#[test]
fn mandatory_standard_library_inventory_is_exact_and_unique() {
    let task =
        fs::read_to_string(repository_root().join("task.md")).expect("task.md must be readable");
    let modules: Vec<&str> = task
        .lines()
        .filter_map(|line| {
            let rest = line
                .strip_prefix("- [ ] ")
                .or_else(|| line.strip_prefix("- [x] "))
                .or_else(|| line.strip_prefix("- [~] "))
                .or_else(|| line.strip_prefix("- [>] "))?;
            let rest = rest.strip_prefix(char::from(96))?;
            let (module, _) = rest.split_once(char::from(96))?;
            Some(module)
        })
        .collect();
    let actual: BTreeSet<&str> = modules.iter().copied().collect();
    let expected: BTreeSet<&str> = EXPECTED_STDLIB_MODULES.iter().copied().collect();

    assert_eq!(modules.len(), 50, "expected exactly 50 inventory entries");
    assert_eq!(actual.len(), 50, "standard-library entries must be unique");
    assert_eq!(actual, expected, "standard-library inventory changed");
}

#[test]
fn compatibility_matrix_is_valid_json_and_has_release_targets() {
    let path = repository_root().join("docs/compatibility-matrix.json");
    let contents = fs::read_to_string(path).expect("compatibility matrix must be readable");
    let matrix: serde_json::Value =
        serde_json::from_str(&contents).expect("compatibility matrix must be valid JSON");
    let targets = matrix["targets"]
        .as_array()
        .expect("compatibility matrix targets must be an array");
    for required in [
        "x86_64-unknown-linux-gnu",
        "x86_64-unknown-linux-musl",
        "x86_64-pc-windows-msvc",
    ] {
        assert!(
            targets.iter().any(|target| target["target"] == required),
            "compatibility matrix is missing target {required}"
        );
    }
}

#[test]
fn changelog_release_headings_dates_sections_and_tag_mapping_are_valid() {
    let path = repository_root().join("CHANGELOG.md");
    let changelog = fs::read_to_string(path).expect("CHANGELOG.md must be readable");
    let tag = std::env::var("GITHUB_REF")
        .ok()
        .and_then(|reference| reference.strip_prefix("refs/tags/").map(str::to_owned));
    let (_, errors) = changelog_versions_and_errors(&changelog, tag.as_deref());
    assert!(
        errors.is_empty(),
        "changelog validation failed:\n{}",
        errors.join("\n")
    );
}

#[test]
fn workspace_package_versions_and_release_metadata_are_consistent() {
    let root = repository_root();
    let workspace = fs::read_to_string(root.join("Cargo.toml")).expect("workspace manifest");
    assert!(workspace.contains("version = \"0.0.6\""));

    let lockfile = fs::read_to_string(root.join("Cargo.lock")).expect("Cargo.lock");
    let crates_dir = root.join("crates");
    let mut package_count = 0usize;
    for entry in fs::read_dir(crates_dir).expect("crates directory") {
        let entry = entry.expect("crate directory entry");
        let manifest_path = entry.path().join("Cargo.toml");
        if !manifest_path.is_file() {
            continue;
        }
        let manifest = fs::read_to_string(&manifest_path).expect("crate manifest");
        let package_name = manifest
            .lines()
            .find_map(|line| {
                line.strip_prefix("name = \"")
                    .and_then(|value| value.strip_suffix('\"'))
            })
            .expect("workspace crate has a package name");
        assert!(
            manifest.contains("version.workspace = true"),
            "{package_name} must inherit the workspace version"
        );
        let lock_entry = format!("name = \"{package_name}\"\nversion = \"0.0.6\"");
        assert!(
            lockfile.contains(&lock_entry),
            "Cargo.lock must pin {package_name} to 0.0.6"
        );
        package_count += 1;
    }
    assert_eq!(package_count, 9, "expected all nine workspace crates");

    let matrix: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(root.join("docs/compatibility-matrix.json")).expect("matrix"),
    )
    .expect("compatibility matrix JSON");
    assert_eq!(matrix["release"], "0.0.6-dev");

    let release =
        fs::read_to_string(root.join(".github/workflows/release.yml")).expect("release workflow");
    assert!(release.contains("tags: [\"v0.0.6\"]"));
    assert!(release.contains("verify-published:"));
}
