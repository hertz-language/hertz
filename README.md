# Hertz

**Hertz is a proposed statically typed, ahead-of-time compiled language in the Python ecosystem.**

Its goal is to combine Python's developer experience and ecosystem with predictable native compilation for code written in Hertz. Hertz is intended to interoperate with existing Python packages and applications rather than require the Python community to rewrite its libraries.

> **Status: Research / pre-alpha.** The current repository contains an early stack-based interpreter prototype. The compiler, type system, CPython interoperability layer, and native runtime described here are design goals, not implemented capabilities.

## Vision

- Keep existing Python source code and workflows unchanged.
- Introduce Hertz as a Python-inspired, statically typed language.
- Compile Hertz programs ahead of time to native machine code.
- Reuse the existing Python ecosystem through a deliberate CPython interoperability strategy.
- Permit Python and Hertz code to call one another.
- Optimize typed Hertz code without requiring Python libraries to be rewritten.
- Make performance claims only from reproducible, equivalent benchmarks.

## Relationship between Python and Hertz

| Concern | Python | Hertz |
|---|---|---|
| Typing model | Dynamic, with optional annotations | Static typing |
| Source extension | `.py` | Proposed `.hz` |
| Execution | Existing Python runtime | Native AOT compilation for Hertz code |
| Python package access | Native | Through CPython interoperability |
| Existing C extensions | Existing CPython behavior | Through compatible CPython runtime/ABI support |
| Performance model | Existing Python implementation | Native optimization for supported Hertz constructs |

Hertz is not intended to replace Python or fork its syntax. Python remains a first-class language and the ecosystem's compatibility anchor.

## Proposed architecture

1. **Frontend:** Python-inspired parser, AST, name resolution, semantic analysis, and type checker.
2. **Type system:** Static primitives, Python-compatible types, generics, unions, protocols, inference, and explicit dynamic interoperability types.
3. **IR:** Typed intermediate representation with explicit Python-object boundaries and runtime checks.
4. **Compiler:** LLVM is the initial candidate for AOT code generation; LLVM and Cranelift should be evaluated before final backend commitment.
5. **Runtime:** Native Hertz runtime plus CPython embedding/interoperability for Python dependencies.
6. **Interop:** Python imports, Python object identity, exceptions, callbacks, async boundaries, C API/ABI and native extensions.
7. **Tooling:** CLI, build system, package integration, diagnostics, formatter, tests, debugger and profiler.

See [docs/](docs/README.md) for the research plan and design documents.

## Compatibility principle

Hertz should not require rewriting NumPy, PyTorch, FastAPI, Django, Pandas, SciPy, OpenCV or other Python libraries for the initial release. The initial strategy is to use CPython for Python modules and extensions while compiling Hertz modules natively.

This means a Hertz executable that imports arbitrary Python modules may still need a CPython runtime. "Hertz is compiled" describes Hertz code; it does not imply that every imported Python dependency is compiled or interpreter-free.

Compatibility must be tested package by package. Source compatibility, semantic compatibility, Python API compatibility and binary extension compatibility are separate guarantees.

## Current repository state

The current `interpreter.py` and `test.hertz` files implement an early stack-based instruction interpreter with commands such as `PRINT`, `READ`, `PUSH`, `SUB` and `JUMP.EQ.0`. This prototype is preserved as historical work. It is not the proposed typed Python-compatible Hertz compiler.

No native compiler, static type checker, CPython bridge or production compatibility layer is claimed to exist yet.

## Research and development sequence

1. Complete the language, runtime, compiler and compatibility specifications.
2. Run architecture spikes for native compilation and CPython interoperability.
3. Implement a small typed Hertz compiler that produces native executables.
4. Embed CPython and demonstrate Python imports and callbacks.
5. Add Python-to-Hertz module interoperability.
6. Build compatibility and performance test suites.
7. Expand language features and platform support based on measured results.

## Non-goals for the first release

- Rewriting the Python standard library or third-party ecosystem.
- Guaranteeing Rust-equivalent performance for every workload.
- Claiming arbitrary Python code can be AOT-compiled without runtime support.
- Replacing CPython before compatibility and performance evidence exists.
- Introducing an independent package ecosystem.

## Contributing

The project is currently in research and specification. Design proposals should include rationale, compatibility consequences, alternatives, and testable acceptance criteria. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

The existing repository's license status should be verified before new licensing claims are made. A permissive open-source license is a proposal, not yet a confirmed project decision.
