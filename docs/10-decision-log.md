# 10 — Decision log

## Accepted working principles

### D-001: Keep Python unchanged
Status: Accepted working principle.
Python source, semantics and ecosystem are not to be modified to adopt Hertz.

### D-002: Hertz is statically typed and AOT compiled
Status: Accepted product direction; exact language rules remain open.
Hertz-defined code should compile to native machine code. The initial model does not require a JIT.

### D-003: Preserve Python ecosystem through CPython first
Status: Recommended initial architecture.
Embed or link CPython for Python dependencies and use documented C API/ABI boundaries. This is the strongest practical initial compatibility strategy.

### D-004: Do not require library rewrites
Status: Accepted product goal with qualification.
No third-party library should be rewritten merely for initial Hertz compatibility. Package-specific adapters or workarounds may still be required. Universal compatibility is not promised.

### D-005: LLVM is the initial backend candidate
Status: Provisional.
Compare LLVM and Cranelift on compile time, code quality, debug support, platform coverage and integration effort before locking the choice.

### D-006: .hz is the proposed source extension
Status: Provisional.
Check tooling and naming conflicts before public release.

## Open decisions
1. Strict typed subset of Python grammar versus separate Python-inspired grammar.
2. Exact semantics of int, fixed-width integers and overflow.
3. Ownership/lifetime model for native Hertz values.
4. Python object representation and reference management.
5. Class, inheritance, metaclass and descriptor support.
6. Async runtime and event-loop integration.
7. Package manager strategy and lockfile.
8. Cross-compilation and supported targets.
9. License, governance and trademark/name review.
10. Whether a later JIT is useful in addition to AOT.
11. Whether selective compilation of Python modules belongs in Hertz or a separate tool.

## Decision process
Every significant decision should include context, options, compatibility impact, security/performance trade-offs, chosen direction, status and reconsideration criteria.
