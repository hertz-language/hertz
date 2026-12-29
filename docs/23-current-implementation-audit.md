# Hertz current implementation audit

**Audit date:** 2026-12-27
**Working branch:** work/v0.0.5-rust-frontend
**Base:** v0.0.4 release commit b7ac811
**Release target:** v0.0.5 (experimental typed-language release; not yet published)

## Language contract

Hertz is an independent, strictly statically typed language implemented in Rust. Its source syntax is Python-style for a selected, versioned Hertz syntax profile. It does not target all Python syntax, Python runtime semantics or CPython package compatibility.

Function parameters and return types require explicit annotations. Supported local scalar types can be inferred from unambiguous initializers. Any is the explicit, never-inferred dynamic escape hatch. object is a safe top type and does not disable static checking. Ownership rules still apply to Any/object.

## Implemented compiler pipeline

| Stage | Current implementation | Limitations |
|---|---|---|
| Source parsing | Hertz-owned Rust lexer, AST and parser for the selected syntax profile | Deliberately partial grammar; not full Python 3.14; parser recovery and statement-level source spans remain limited |
| Semantic analysis | Hertz AST lowering, strict scalar type checking, Any/object type algebra, basic local inference and conservative move analysis | Limited functions, expressions, scopes and control flow; Any/object runtime and full borrow checker are not implemented |
| Diagnostics | Shared stable codes, source excerpts, Unicode/tab-aware positions, JSON output, parser spans and function-level semantic spans | Expression-level semantic spans, full parser recovery and MIR/backend source maps remain incomplete |
| MIR | Typed semantic-IR-to-MIR lowering and mandatory verifier for supported operations/control flow | Runtime-aware MIR, broad type coverage, fuzz/property testing and full source maps remain deferred |
| Native code generation | Cranelift consumes verified MIR and emits objects for int/bool plus IEEE-754 binary64 float arithmetic, comparisons and direct-call ABI | Any, object and broader runtime-backed types are not emitted |
| Linking | Linux GNU ld/glibc path; Windows MSVC/Windows SDK path | Linux locally verified; Windows hosted CI must pass before release; macOS and ARM64 are not supported |
| Runtime | Minimal process entrypoint and isolated Rust value/runtime prototype | No stable generated-code runtime ABI, complete object model, drop glue or standard library |
| CLI updates | Stable GitHub release lookup, version selection, SHA-256 sidecar verification, binary smoke test, Linux atomic replacement/rollback and Windows post-exit helper | No signed release metadata, beta/nightly channels, proxy/offline support or Windows end-to-end test yet |
| Installers | Linux x86_64 glibc/musl shell installer and Windows x86_64 PowerShell installer with checksum verification | No native deb/rpm/AppImage/MSI packages, additional architectures, integrated uninstall or native linking on musl hosts |
| Package management | Spectrum commands are reserved but package registry/dependency operations are not implemented | Registry, resolver, lockfile, install and publish remain future work |

## CLI contract

Implemented compiler commands include help, version, status, doctor, parse, check, object, link, compile and run. The v0.0.5 branch adds:

- hz self-update
- hz self-update --check
- hz self-update --version VERSION

Self-update is distinct from hz update, which is reserved for project dependencies. It targets the latest stable release by default and refuses an automatic downgrade when the installed version is newer.

Spectrum commands remain reserved/planned and must not be advertised as implemented package-manager functionality.

## Local verification evidence

The connected Linux machine passed:

- cargo fmt --all -- --check
- cargo clippy --workspace --all-targets --all-features -- -D warnings
- cargo test --workspace --all-features (104 unit/integration tests; doc tests also passed)
- cargo build --workspace --release
- git diff --check
- Linux installer shell syntax validation
- changelog and task inventory validators
- compatibility matrix JSON validation

The Linux installer was exercised in a temporary install directory against the published v0.0.4 release. The live self-update check was exercised against GitHub's latest stable release and correctly avoided downgrading the local v0.0.5 development build.

Cross-target cargo check passed for x86_64-pc-windows-msvc, x86_64-pc-windows-gnu and x86_64-unknown-linux-musl, including all targets/features. Windows hosted tests, native linker execution and PowerShell installer execution have not yet been observed for this branch. Cross-target type checking does not replace a Windows runner release test.

## v0.0.5 release boundary and deferred work

1. Expand and version the selected Hertz syntax profile with valid/invalid conformance fixtures.
2. Add precise statement/expression spans and parser recovery.
3. Implement dynamic Any/object runtime representation, ownership and ABI before enabling native execution.
4. Add safe object narrowing, unions, optionals, generics and broader inference.
5. Complete ownership/borrow analysis and runtime drop glue.
6. Implement class semantics, module/import resolution, exceptions, pattern matching, async/generators and standard-library foundations only through explicit milestones.
7. Add release signatures, a standalone signed release manifest, more Linux package formats, additional architectures and Windows install/upgrade/uninstall integration.

## Compatibility statement

A Hertz source file may use Python-style syntax and still be rejected because its construct is outside the selected Hertz profile or lacks static/runtime semantics. Parser acceptance is not proof of type-checking, native execution or Python compatibility. No CPython fallback is permitted.
