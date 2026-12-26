# 05 — Compiler architecture

## Intended pipeline

Source loading -> .hz and supported .py frontends -> AST/source mapping -> name resolution/import graph -> static type checking -> typed HIR and backend-neutral IR -> optimization -> native backend -> object generation -> linking against the independent Hertz runtime -> reproducible packaging.

LLVM is the first backend candidate, not yet integrated or finally selected. A backend spike must compare LLVM and Cranelift on correctness, compile time, code quality, debug support, target coverage, binary size and implementation cost.

The .py frontend accepts a defined typed subset and emits explicit diagnostics for unsupported dynamic behavior. It must never execute CPython or silently delegate to it.

The IR represents primitive and aggregate values, control flow, calls, errors, module boundaries, ownership/lifetime operations, source locations and native ABI calls. It must not encode CPython object handles or require CPython runtime services.

Optimization candidates include constant folding, propagation, dead-code elimination, inlining, bounds-check elimination where proven safe, loop transformations, specialization, vectorization and link-time optimization. Every pass requires correctness tests.

## Release honesty

The current workspace is only a Rust scaffold. The CLI reports version and project status; it does not parse or compile Hertz programs.
