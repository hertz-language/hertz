# Hertz roadmap

## Current milestone — v0.0.4 foundations (in development)

The current development branch adds a shared source-aware diagnostic model, connects parser diagnostics to semantic/CLI output, introduces a backend-independent MIR model with a structural verifier, and adds automated validation for the complete 50-module standard-library inventory. It does not yet include a Hertz-owned lexer/parser, general-purpose runtime, memory model, module loader, package manager or standard library. The current compiler includes an initial typed semantic-IR-to-MIR lowering pipeline and structural MIR verifier; full SSA/CFG verification and complete source-span propagation remain pending. The parser is still a Ruff Python 3.14 adapter. See [`docs/20-v0.0.4-foundations.md`](docs/20-v0.0.4-foundations.md) and [`task.md`](task.md). v0.0.4 must not be released until its agreed scope passes the Linux and Windows gates.

## Previous milestone — v0.0.3 experimental native compiler

The v0.0.3 branch replaces the v0.0.2 Python AST + C bootstrap with a Rust-native parser adapter, restricted static checker, Cranelift object backend, and native Linux/Windows x86_64 linkers. It targets only the executable subset documented in `docs/19-v0.0.3-release-scope.md`.

The v0.0.3 release is published. Its release artifacts and scope are recorded in the tagged release and `CHANGELOG.md`; the current development branch is not the same artifact as the published release. New releases must pass the exact target build, native link/run, archive, checksum and dependency-inspection gates before publication.

## Follow-on milestones

1. Build a Hertz-owned parser, AST, source mapping, structured diagnostics and full grammar conformance corpus.
2. Expand static semantics and define a backend-independent verified MIR.
3. Implement the independent Hertz runtime, strings, collections, memory ownership and standard library.
4. Add module/import resolution and a reproducible package manager.
5. Add formatter, linter, test runner, documentation generator, LSP and debugger.
6. Benchmark compiler/runtime behavior with reproducible methodology before making performance claims.
7. Implement HME migration tooling and eventually self-host compiler components.
8. Expand targets to macOS and ARM64 after the Linux/Windows ABI and runtime contracts stabilize.

## Current implementation evidence

The current CLI command map is documented in `docs/15-cli-command-reference.md`. The exact implemented subset, known semantic differences and platform claims are recorded in `docs/COMPATIBILITY-MATRIX.md` and `docs/19-v0.0.3-release-scope.md`. Planned Spectrum commands are not implemented merely because they appear in CLI help.

## Compatibility policy

Every capability must be classified independently as parsed, type-checked, lowered, runtime-supported and standard-library-supported. Full Python grammar syntax must never be presented as full Python semantic or runtime compatibility. No CPython fallback is permitted.
