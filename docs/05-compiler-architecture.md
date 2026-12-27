# 05 — Compiler architecture

## Intended pipeline

Source loading -> Rust-native Python 3.14 parser -> Hertz-owned source AST -> name resolution/import graph -> static type checking -> typed HIR -> backend-neutral MIR/control-flow graph -> optimization -> Cranelift native backend -> object generation -> platform linker against the independent Hertz runtime -> reproducible packaging.

## v0.0.3 implementation state

The current release candidate connects `hertz-parser`, `hertz-semantic`, `hertz-codegen`, and `hertz-linker` into a Rust-native pipeline. The parser uses pinned Ruff Python parser crates configured for Python 3.14 grammar. The semantic frontend lowers a deliberately narrow source subset into a typed IR. Cranelift emits native object code for annotated integer/boolean functions, locals, assignments, direct calls, supported arithmetic/comparisons, branches, loops and returns.

Linux x86_64 linking uses GNU `ld` with glibc startup objects. Windows x86_64 linking uses MSVC `link.exe`, a generated `mainCRTStartup` wrapper, and the Windows SDK `kernel32.lib` import library. The executable entrypoint is `main() -> int` with no parameters. The compiler path does not invoke Python or generate C.

This is not a general-purpose runtime or complete Python implementation. There is no Hertz standard library, import graph, object model, heap/GC, string/collection runtime, package manager, formatter, LSP or self-hosting in this milestone. The exact v0.0.3 release contract is documented in `19-v0.0.3-release-scope.md`; the machine-readable capability record is `compatibility-matrix.json`.

## Backend decision

Cranelift is the current implementation candidate because the object backend can be embedded in the Rust compiler and targets native object generation. The decision remains provisional until the implementation is benchmarked and validated for Linux and Windows, including debug metadata, link integration, binary size, compile time, and runtime behavior.

## IR requirements

The IR must represent primitive and aggregate values, control flow, calls, errors, module boundaries, ownership/lifetime operations, source locations and native ABI calls. It must not encode CPython object handles or require CPython runtime services.

Optimization candidates include constant folding, propagation, dead-code elimination, inlining, bounds-check elimination where proven safe, loop transformations, specialization, vectorization and link-time optimization. Every pass requires correctness tests.

## Release honesty

v0.0.3 is explicitly an experimental compiler prototype for the documented subset. It must not claim full Python compatibility or a general Hertz runtime. Release is gated on the exact Linux and Windows builds, tests, native link/run smoke tests, dependency inspection, and packaged-archive verification passing on the same commit.
