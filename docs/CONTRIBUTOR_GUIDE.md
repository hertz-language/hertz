# Hertz Contributor Guide

Hertz uses a selected Python-style syntax profile; its compiler and runtime are implemented in Rust. Read README.md, task.md and the compatibility documents before selecting work.

## Tracks
- Compiler/Rust: lexer, parser, typed semantic analysis, HIR/MIR, verifier, Cranelift and CLI.
- Testing: parser fixtures, negative diagnostics, integration and regression tests, platform validation.
- Documentation: installation, examples, architecture and implementation boundaries.
- Tooling/CI: reproducible environments, scripts, release automation and security.

## Environment
1. Install Git and native linker prerequisites from INSTALL.md.
2. Install rustup; rust-toolchain.toml pins the toolchain.
3. Clone the repository and enter its root.
4. Run ./scripts/dev-setup.sh.
5. Run ./scripts/validate.sh before submitting.

## Focused Cargo testing

Run commands from the repository root. Cargo workspace members are declared in the root Cargo.toml.

List workspace packages:
```sh
cargo metadata --no-deps --format-version 1
```

Run every unit and integration test in one workspace crate:
```sh
cargo test -p hertz-parser
```

Run one named integration test (the test target is the file name under the crate's `tests/` directory):
```sh
cargo test -p hertz-parser --test malformed_function_signatures rejects_missing_parameter_delimiter_with_source_location
```

When a crate has no integration-test target with that name, use its unit-test filter instead:
```sh
cargo test -p hertz-parser rejects_missing_parameter_delimiter_with_source_location
```

For compile-only checks, use:
```sh
cargo check -p hertz-parser --all-targets
```

Before submitting changes, run the full repository validation entry point:
```sh
./scripts/validate.sh
```

The focused commands establish only the selected crate/test result on the current host. They do not qualify other platforms, generated native executables, release archives or installers. Do not claim such validation unless the relevant hosted workflow and artifact smoke tests have passed.

## Architecture
- crates/: compiler, runtime and tooling workspace crates.
- docs/: language design, compatibility, RFCs, architecture and policies.
- tests/: conformance and regression coverage.
- examples/: Hertz programs.
- scripts/: local setup and validation.

## First contribution
Search issues and pull requests for duplicate work. Confirm scope with maintainers, create a focused branch, implement the smallest change with tests, run validation, update docs, then open a PR explaining compatibility and platform impact.

## RFC gate
An accepted RFC is required before changing source syntax, semantics, type-system rules, runtime ABI, package format or public standard-library APIs.

## Review
Include positive, negative, boundary and regression cases as appropriate. Parser acceptance does not prove semantic validity or executability. Unsupported constructs must fail with diagnostics; never silently miscompile. Do not add CPython or C-source fallbacks.

## Community and security
Use GitHub issues and PRs as the source of truth. Confirm Discussions and other community channels in organization settings before claiming they are enabled. Report vulnerabilities privately using SECURITY.md.
