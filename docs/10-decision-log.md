# 10 — Decision log

## Accepted decisions

- D-001: Hertz is statically checked and ahead-of-time/native-execution oriented.
- D-002: Generated Hertz executables must not embed, link, bundle, invoke, or fall back to CPython.
- D-003: `.hz` is canonical Hertz source; `.py` is a Python migration/input format.
- D-004: Hertz source uses Python-style syntax for a selected, versioned language profile; it does not target all Python syntax. Proprietary fn/let syntax is not part of the language.
- D-005: Full grammar parsing and native executable semantic support are separate capabilities.
- D-006: Unsupported constructs must produce diagnostics, never silent fallback.
- D-007: The initial bootstrap uses Python 3.14 AST at compile time and a C11 code-generation backend. This is temporary, not the final compiler architecture.
- D-008: CPython extensions do not load directly. CPython-independent native libraries may be bound through a future Hertz ABI.
- D-009: Python `int` semantics are arbitrary precision; fixed-width native integer representations must not be claimed as equivalent.
- D-010: The Migration Engine is a first-class product requirement.

- D-011: Hertz uses strict static typing by default. Function parameters/returns require annotations; local inference is permitted when unambiguous; Any is an explicit, never-inferred dynamic escape hatch; object remains statically checked.\n\n## Open decisions

1. Final independent Hertz parser and grammar conformance implementation.
2. Arbitrary-precision integer representation and overflow semantics.
3. Ownership, lifetime, allocation and garbage-collection strategy.
4. Class/object model and exception semantics.
5. Module/package format and dependency resolution.
6. Native Extension ABI stability and safety.
7. Production backend choice after LLVM/Cranelift benchmarking.
8. Supported platforms and cross-compilation.
