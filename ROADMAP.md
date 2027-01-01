# Hertz roadmap

## Current milestone — v0.0.6 runtime and language expansion

v0.0.6 expands the compiler and internal Rust runtime while preserving strict typing and the selected Python-style syntax profile. It is experimental and is not a release candidate.

### Implemented foundations visible in the branch

- Hertz-owned Rust lexer/parser/AST for the selected syntax profile.
- Typed semantic analysis and Cranelift backend for the qualified scalar subset, including float support recorded in the machine-readable compatibility matrix.
- MIR ownership foundations: move paths, borrow records, reference bindings, CFG loan liveness, place-sensitive initialization and limited deterministic drop elaboration.
- Rust-owned runtime value primitives for selected scalar, string, bytes and collection values.
- Internal synchronous TCP and bounded HTTP/1.x helpers.
- Module graph/export inspection and class declaration/annotation checking.
- CLI inspection commands for module graph and class declarations.

### Not yet release-qualified

- Source-level generated-code ABI for runtime values and networking.
- Complete cross-module import injection, type checking and native multi-object linking.
- Class instances, construction, fields, method dispatch, native object layout and destruction.
- Complete ownership/borrowing soundness, call/return lifetime contracts and native ownership/drop ABI.
- Full verified MIR SSA/CFG invariants and mandatory verification on every backend entry point.
- Windows hosted native qualification and actual artifact installation.
- Musl generated-program linking; a musl CLI artifact is not proof of native linker support.
- Execution of all authored but unexecuted regression tests.
- Published artifact signing and provenance verification.

See docs/v0.0.6-github-validation.md, docs/COMPATIBILITY-MATRIX.md, docs/compatibility-matrix.json, docs/40-runtime-networking-implementation.md and task.md.

## Follow-on milestones

1. Complete v0.0.6 source-to-MIR-to-backend integration and release qualification.
2. Complete ownership and runtime ABI contracts before exposing general runtime APIs.
3. Add stable string, bytes, collection and error semantics through parser, type checker, MIR, runtime and backend.
4. Complete module/import resolution, class/object semantics and multi-object linking.
5. Build a reproducible Spectrum package manager and registry integration.
6. Add formatter, linter, test runner, documentation generator, LSP and debugger.
7. Expand the 50-module standard library according to its dependency graph.
8. Benchmark only implemented features using reproducible methodology.
9. Qualify macOS and ARM64 after host ABI/runtime contracts stabilize.
10. Pursue self-hosting only after language, runtime, modules, build tools and bootstrap prerequisites pass.

## Compatibility policy

Every capability must be classified independently as parsed, type-checked, lowered, native-executable, runtime-supported and standard-library-supported. Internal Rust implementation does not automatically imply source-level Hertz support. Full Python compatibility is not claimed and no CPython fallback is permitted.
