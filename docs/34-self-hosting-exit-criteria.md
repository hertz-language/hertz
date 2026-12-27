# Self-hosting prerequisites and exit criteria

**Status:** Long-term milestone definition. Hertz is not currently capable of building its own compiler.

## Prerequisites

Self-hosting work must not begin until the language has:
- a stable, documented source grammar and Hertz-owned parser sufficient for compiler sources;
- modules, deterministic imports and package/build tooling;
- static semantics, generics or other type features required by compiler code;
- strings, collections, error handling, memory management and file I/O;
- a stable runtime ABI and standard-library subset;
- a test runner, formatter and diagnostics suitable for compiler development;
- a bootstrap compiler with reproducible build instructions.

## Stage gates

1. **Compiler components:** port a small leaf utility to Hertz and compare behavior against the Rust implementation.
2. **Frontend bootstrap:** compile a Hertz-owned parser or compiler frontend component with the bootstrap compiler.
3. **Full compiler build:** build the complete Hertz compiler from Hertz source using the Rust bootstrap compiler.
4. **Stage-2 equivalence:** use the stage-1 compiler to build stage 2; compare compiler outputs, tests and deterministic artifacts.
5. **Reproducibility:** independent clean environments produce equivalent stage-2 artifacts.
6. **Trust and release:** document bootstrap provenance, trusted seed compiler, update process and recovery path.

## Exit criteria

Self-hosting is achieved only when:
- a clean checkout can build the compiler without manually generated intermediate source;
- stage-1 and stage-2 compilers pass the same conformance and regression suite;
- repeated stage-2 builds are reproducible under the documented environment;
- no hidden CPython fallback or undeclared host-language runtime is used by Hertz-built compiler code;
- the bootstrap chain and trusted artifacts are documented and independently reviewable.

Self-hosting is not a prerequisite for an early usable Hertz release. It must not displace runtime correctness, package safety or cross-platform support.
