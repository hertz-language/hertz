# Contributing to Hertz

Hertz is an experimental native compiler project. Hertz source uses a deliberately selected Python-style syntax profile; the compiler and runtime are implemented in Rust. Read the [Contributor Guide](docs/CONTRIBUTOR_GUIDE.md), [compatibility matrix](docs/compatibility-matrix.json), [RFC policy](docs/rfcs/README.md) and [security policy](SECURITY.md) before starting.

## Choose a contribution track

- **Compiler / Rust:** lexer, parser, semantic analysis, HIR/MIR, verifier, Cranelift backend and CLI.
- **Testing:** parser fixtures, diagnostics, integration tests, regression tests and platform validation.
- **Documentation:** installation, examples, architecture and accurate implementation boundaries.
- **Tooling / CI:** development environments, setup scripts, validation, release automation and security.

## First contribution

1. Search open issues and pull requests for duplicate work.
2. Select a bounded issue and confirm scope/assignment with maintainers.
3. Create a focused branch from the current default branch.
4. Implement the smallest change with tests for positive, negative, boundary and regression behavior.
5. Run `./scripts/dev-setup.sh` once, then `./scripts/validate.sh`.
6. Update documentation and compatibility records only when behavior is verified.
7. Open a pull request using the repository template and explain compatibility, validation and platform assumptions.

## Engineering requirements

- Preserve Python-style Hertz source. Do not add custom `fn`, `let`, brace-delimited blocks, `struct`, `trait` or `impl` source syntax.
- Do not add CPython runtime/parser fallbacks or C-source generation.
- Reject unsupported constructs; never silently miscompile or fall back to Python.
- Parser acceptance does not imply semantic validity or executable support.
- Document unsafe code, native ABI, memory ownership and platform assumptions.
- Keep task status, compatibility matrices and documentation consistent with verified behavior.

## RFC gate

An accepted RFC is required before implementation changes to source syntax, semantics, type-system rules, runtime ABI, package format or public standard-library APIs.

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
```

Run platform-specific build and native execution tests for every target affected. A cross-target type check is not a substitute for the corresponding hosted CI job.

## Community and security

Use GitHub issues and pull requests as the source of truth. Confirm GitHub Discussions and organization-wide community channels in organization settings before claiming they are enabled. Report vulnerabilities privately using [SECURITY.md](SECURITY.md).
