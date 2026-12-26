# 05 — Compiler architecture (proposal)

## Pipeline
1. Source loading and diagnostics.
2. Lexer/parser and AST.
3. Name resolution and import graph.
4. Type checking and inference.
5. Semantic lowering.
6. Typed intermediate representation (IR).
7. Optimization passes.
8. LLVM or alternative backend lowering.
9. Native object generation.
10. Linking, runtime packaging and debug metadata.

## Backend choice
LLVM is the initial candidate because it offers mature optimization and multi-target native code generation. Cranelift should be evaluated as an alternative, particularly for compile speed and implementation complexity. Do not commit to a backend until a small benchmark spike compares generated code, compile time, debug support, target coverage and integration effort.

## IR requirements
The IR should represent:
- Fixed-width numeric values.
- Python arbitrary-precision integer operations.
- Python object handles.
- Calls into Python APIs.
- Exceptions and control-flow edges.
- Ownership/refcount operations at Python boundaries.
- Generics after specialization or through runtime representations.
- Async state machines or calls into a chosen async runtime.
- Source locations for diagnostics and debugging.

## Optimization candidates
- Constant folding and propagation.
- Dead-code elimination.
- Inlining.
- Escape analysis where provable.
- Bounds-check elimination where safe.
- Devirtualization with valid assumptions.
- Loop optimizations.
- SIMD/vectorization.
- Specialization of generic functions.
- Link-time optimization.

Every transformation must preserve Hertz semantics. Floating-point reassociation and overflow assumptions require explicit language rules.

## AOT and runtime behavior
Pure Hertz programs should produce native executables without an interpreter. Hertz programs importing Python packages may embed or link CPython. This runtime dependency must be visible in build metadata and deployment output.

## Build modes
- Debug: correctness, debug symbols, minimal optimization.
- Release: optimized native output.
- Release-size: optimize binary size.
- Profile: instrumentation for benchmark-guided optimization.

## Open questions
- LLVM ORC JIT is not required for the initial AOT language; should it be a later optional tier?
- Static or dynamic linking of runtime components?
- Cross-compilation strategy?
- LTO and PGO support?
- Reproducible builds and deterministic artifacts?
