# 10 — Decision log

## Accepted product constraints

- D-001: Hertz is statically typed and AOT-oriented. The initial release does not claim a functioning native compiler.
- D-002: Independent runtime; no CPython embedding, linking, bundling, invocation or fallback. This supersedes earlier research notes proposing embedded CPython.
- D-003: .hz is the native source extension, pending ecosystem and naming review.
- D-004: .py frontend is a documented typed subset, not arbitrary Python compatibility.
- D-005: CPython extensions do not load directly. CPython-independent native libraries may be wrapped through the Hertz Native Extension ABI.
- D-006: LLVM is the initial backend candidate, not a final commitment.
- D-007: HME is a first-class migration tool for dependency and dynamic-feature analysis.

## Open decisions

1. Exact grammar and Python subset.
2. Integer widths, overflow and numeric semantics.
3. Ownership, lifetime and memory management.
4. Object model and class semantics.
5. Exception model and stack traces.
6. Async and concurrency model.
7. Module/package format and dependency resolution.
8. Native Extension ABI versioning and safety.
9. Supported platforms and cross-compilation.
10. License, governance and trademark review.
