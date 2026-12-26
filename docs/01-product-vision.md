# 01 — Product vision

## Definition
Hertz is a statically typed, ahead-of-time compiled language designed for Python-like development and interoperability with the existing Python ecosystem.

## Problem
Python offers excellent productivity, dynamic APIs and a broad ecosystem. CPU-bound Python-level execution can incur dynamic dispatch, object and interpreter overhead. Existing acceleration techniques help particular workload classes but introduce trade-offs in compatibility, typing, warm-up, deployment or supported language features.

Hertz investigates a complementary path: typed code can compile to native machine code, while Python remains unchanged and usable through an interoperability runtime.

## Product principles
1. **Python is not modified.** Existing .py code retains its language semantics and workflow.
2. **Hertz is statically typed.** Type correctness is checked before native compilation, with explicit boundaries for dynamic Python values.
3. **Native compilation is the default for Hertz code.** The initial language target is AOT compilation, not an interpreter-only execution model.
4. **The Python ecosystem is reused.** Do not rewrite established libraries merely to make them importable from Hertz.
5. **Interop must be honest.** Python dependencies can still execute on CPython; a compiled Hertz executable may therefore bundle or depend on CPython.
6. **Correctness before optimization.** Preserve observable behavior at boundaries and validate with differential tests.
7. **Evidence before claims.** Compare equal algorithms, inputs, build modes and hardware.

## Intended users
- Python developers with performance-sensitive components.
- AI/ML and scientific-computing developers.
- Backend and infrastructure engineers.
- Teams wanting native deployment while retaining Python package access.
- AI coding agents that benefit from explicit static types and compiler diagnostics.

## Goals
- A usable statically typed language with Python-inspired syntax.
- Native AOT compilation for Hertz-defined code.
- Import and call Python modules through CPython interoperability.
- Expose compiled Hertz modules to Python.
- Support Python objects, exceptions, callbacks and async integration.
- A compatibility suite for common pure-Python and native-extension packages.
- Reproducible performance and memory benchmarks.

## Non-goals for initial versions
- Complete independent reimplementation of CPython.
- Universal native compilation of arbitrary Python code.
- Automatic rewriting of every Python package.
- Guaranteeing Rust performance on every workload.
- Reimplementing NumPy, PyTorch, CUDA, or the Python standard library.
- Removing CPython from applications that depend on arbitrary Python packages.

## Success measures
- Correct native execution for the supported Hertz language subset.
- Demonstrated Python-to-Hertz and Hertz-to-Python calls.
- Documented compatibility results for named package/version/platform combinations.
- Stable error and exception translation.
- Measured performance on pyperformance and domain-specific benchmarks.
- No regression of Python source or behavior caused by adopting Hertz.

## Product positioning
Python stays Python. Hertz adds a statically typed native-compilation path that can work with Python rather than replacing its ecosystem.
