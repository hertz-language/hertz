# 09 — Development roadmap

All durations are planning estimates and overlap is possible. They are not delivery commitments.

## Stage 0 — Research and specification
Deliverables:
- Existing implementation review.
- Language and type-system specification.
- Runtime/interop architecture.
- Compiler backend comparison.
- Compatibility matrix design.
- Benchmark methodology.
- Risk and decision log.

Exit criteria: design reviewed; unresolved questions explicitly recorded.

## Stage 1 — Native compiler spike
Deliverables:
- Minimal lexer/parser or proven parser integration.
- Typed functions and primitive types.
- Semantic diagnostics.
- Typed IR.
- LLVM or selected backend code generation.
- Native executable for pure Hertz programs.

Exit criteria: tests compile and run; correctness verified against expected results.

## Stage 2 — CPython interoperability spike
Deliverables:
- Embed supported CPython version.
- Import a pure Python module.
- Import a representative native extension package.
- Pass Python objects safely.
- Preserve exceptions and callbacks.
- Document runtime packaging.

Exit criteria: reproducible examples and explicit limitations.

## Stage 3 — Python/Hertz module interop
Deliverables:
- Python calls compiled Hertz module.
- Hertz calls Python module.
- Stable exported ABI for Hertz modules.
- Type stub integration.
- Cross-language error handling.

Exit criteria: tested bidirectional calls in a supported environment.

## Stage 4 — Toolchain
Deliverables:
- hertz check, hertz build, hertz run, hertz test.
- Project configuration.
- Dependency/runtime packaging.
- Diagnostics and source maps.
- Debug symbols.

Exit criteria: a documented sample project builds from a clean machine.

## Stage 5 — Compatibility validation
Deliverables:
- Package/version/OS matrix.
- Native extension tests.
- Async, threading and callback tests.
- CI across target platforms.

Exit criteria: published test results; no blanket compatibility claim.

## Stage 6 — Optimization
Deliverables:
- Profile-guided optimization.
- Inlining and constant propagation.
- Vectorization where safe.
- Allocation and memory analysis.
- Benchmark comparisons.

Exit criteria: repeatable improvement on selected workloads with no semantic regression.

## Stage 7 — Developer preview and ecosystem
Deliverables:
- Versioned language spec.
- Documentation, examples and migration guidance.
- Package distribution strategy.
- Release policy and security process.
- Contributor process.

Exit criteria: external developers can install, build, test and report issues.

## Planning estimates
A small experienced team may produce a basic native compiler prototype in a few months. Python interoperability and a credible developer preview require additional work. Production-grade compatibility, multi-platform packaging, tooling and ecosystem support can take years. Timelines depend on scope and cannot guarantee universal compatibility.
