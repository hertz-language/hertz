# 05 — Compiler architecture

## Intended pipeline

Source loading -> Rust-native Python 3.14 parser -> Hertz-owned source AST -> name resolution/import graph -> static type checking -> typed HIR -> backend-neutral MIR/control-flow graph -> optimization -> Cranelift native backend -> object generation -> platform linker against the independent Hertz runtime -> reproducible packaging.

## v0.0.3 implementation state

The workspace now contains separate `hertz-parser`, `hertz-types`, `hertz-semantic`, and `hertz-codegen` crates. The parser adapter uses a Rust-native grammar implementation configured for Python 3.14. Representative fixtures cover generic type parameters/defaults, type aliases, template strings, f-strings, comprehensions, async syntax, pattern matching and exception groups; this is not yet a full differential grammar conformance corpus. The type algebra and a small typed semantic IR/checker exist independently. The Cranelift prototype emits object files for a restricted integer/bool subset.

The parser, semantic checker, Cranelift backend and platform linker are now connected for a deliberately restricted executable subset. `hertz parse`, `check`, `object`, `compile` and `run` no longer invoke Python or generate C. The Linux x86_64 linker uses GNU ld with glibc startup objects. The Windows x86_64 linker uses MSVC `link.exe`, a generated `mainCRTStartup` wrapper, and the Windows SDK `kernel32.lib` import library. Linux link/run is locally verified; Windows link/run is configured for hosted CI verification. There is not yet a general-purpose Hertz runtime or import graph.

## Backend decision

Cranelift is the current implementation candidate because the object backend can be embedded in the Rust compiler and targets native object generation. The decision remains provisional until the implementation is benchmarked and validated for Linux and Windows, including debug metadata, link integration, binary size, compile time, and runtime behavior.

## IR requirements

The IR must represent primitive and aggregate values, control flow, calls, errors, module boundaries, ownership/lifetime operations, source locations and native ABI calls. It must not encode CPython object handles or require CPython runtime services.

Optimization candidates include constant folding, propagation, dead-code elimination, inlining, bounds-check elimination where proven safe, loop transformations, specialization, vectorization and link-time optimization. Every pass requires correctness tests.

## Release honesty

A parser adapter, type checker prototype, or object-code generator is not a complete native compiler. v0.0.3 must not be released until AST-to-HIR lowering, semantic checking, MIR verification, backend lowering, runtime/link integration, Python/C toolchain removal, cross-platform testing and clean-machine installation all pass.
