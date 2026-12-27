# Hertz roadmap

## Current milestone — v0.0.3 experimental native compiler

The v0.0.3 branch replaces the v0.0.2 Python AST + C bootstrap with a Rust-native parser adapter, restricted static checker, Cranelift object backend, and native Linux/Windows x86_64 linkers. It targets only the executable subset documented in `docs/19-v0.0.3-release-scope.md`.

Release gates and current status are tracked in [`task.md`](task.md). Do not create the v0.0.3 tag until the exact Linux and Windows builds, native link/run tests, archive checksums, extraction tests, and dependency inspections pass.

## Follow-on milestones

1. Build a Hertz-owned parser, AST, source mapping, structured diagnostics and full grammar conformance corpus.
2. Expand static semantics and define a backend-independent verified MIR.
3. Implement the independent Hertz runtime, strings, collections, memory ownership and standard library.
4. Add module/import resolution and a reproducible package manager.
5. Add formatter, linter, test runner, documentation generator, LSP and debugger.
6. Benchmark compiler/runtime behavior with reproducible methodology before making performance claims.
7. Implement HME migration tooling and eventually self-host compiler components.
8. Expand targets to macOS and ARM64 after the Linux/Windows ABI and runtime contracts stabilize.

## Compatibility policy

Every capability must be classified independently as parsed, type-checked, lowered, runtime-supported and standard-library-supported. Full Python grammar syntax must never be presented as full Python semantic or runtime compatibility. No CPython fallback is permitted.
