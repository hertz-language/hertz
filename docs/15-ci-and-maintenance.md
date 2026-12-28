# 15 — CI, platform validation and repository automation

## Current compiler support boundary

The CI pipeline validates the Hertz compiler as a Rust program on each host platform. It only runs Hertz-generated native executable smoke tests on platforms whose native linker integration is implemented and declared in `docs/compatibility-matrix.json`.

- Linux x86_64 glibc: compiler build and generated-program smoke tests.
- Linux x86_64 musl: static CLI artifact validation; generated-program linking is not declared supported.
- Windows x86_64 MSVC: compiler build and generated-program smoke tests.
- Linux ARM64 glibc: compiler-host build and test-binary compilation only; native linking and architecture-specific test execution are not implemented yet.
- macOS ARM64: compiler-host build and test-binary compilation only. Hertz-generated native program linking and architecture-specific codegen test execution are not declared supported yet.

A passing compiler build or test-binary compilation on ARM64/macOS does not imply that Hertz-generated programs can be linked or executed there. Host-validation jobs use `cargo test --no-run` because current codegen tests assert x86_64-specific object properties.

## Workflows

| Workflow | Trigger | Purpose |
|---|---|---|
| `ci.yml` | PRs to main/develop/staging, pushes to those branches, manual | Formatting, Clippy, tests, release builds, installer checks, native smoke tests |
| `workflow-validation.yml` | Workflow changes, weekly, manual | actionlint and full-SHA Action pin enforcement |
| `secret-scan.yml` | PR, branch pushes, manual | Full-history Gitleaks scan |
| `security-audit.yml` | Cargo dependency changes, branch pushes, weekly, manual | RustSec advisory audit of Cargo.lock |
| `fuzz.yml` | Parser/fuzz changes, weekly, manual | Fuzz the Hertz-owned parser |
| `miri.yml` | Rust source changes, weekly, manual | Miri tests for pure Rust compiler components |
| `pr-labeler.yml` | PR opened/updated | Apply existing labels based on changed paths |
| `pr-title.yml` | PR opened/edited/updated | Validate conventional PR title |
| `issue-auto-assign.yml` | Bug label applied | Assign bug reports to the repository maintainer |
| `contributor-welcome.yml` | First-time issue/PR | Provide contributor guidance |
| `release.yml` | Version tag pushed | Build, verify, checksum and publish release artifacts |

## Local verification

Core checks:

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo build --locked --workspace --release
cargo audit
sh -n scripts/install-hz.sh
```

Parser fuzzing (nightly Rust):

```sh
cargo +nightly install cargo-fuzz --locked
cargo +nightly fuzz run parse_module -- -max_total_time=120
```

Miri (nightly Rust):

```sh
cargo +nightly miri setup
cargo +nightly miri test -p hertz-parser -p hertz-types -p hertz-diagnostics -p hertz-mir -p hertz-semantic
```

## Security rules

- Workflow tokens default to read-only; write permissions are scoped to the specific issue/PR job that needs them.
- Third-party Actions in CI/release/security workflows are pinned to full commit SHAs.
- Checkout disables persisted credentials when subsequent steps do not need authenticated Git operations.
- Fork pull requests never receive deployment or release credentials.
- Release publishing is isolated in a separate job with `contents: write`.
- Cargo audit reports vulnerable or unmaintained dependencies; findings must be reviewed and fixed or explicitly risk-accepted.
- Fuzzing and Miri are scheduled and manually triggerable; they are not substitutes for the normal deterministic CI gate.

## Deliberate limitations

- Linux ARM64 is compiler-host and test-compilation validation only; native linking, test execution, and release distribution remain unsupported.
- macOS is compiler-host and test-compilation validation only until the Hertz native linker supports Mach-O and architecture-aware codegen tests are implemented.
- Windows ARM64 and Linux ARM64 musl are not release targets.
- Performance benchmarks are not merge-blocking until stable baselines and variance thresholds exist.
- Miri only covers selected pure Rust components; it does not validate Cranelift-generated programs or platform linkers.
- Fuzzing starts with the parser entry point. Additional semantic, MIR and code-generation fuzz targets require dedicated safe input generators.
