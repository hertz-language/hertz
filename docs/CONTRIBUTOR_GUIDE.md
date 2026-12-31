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
