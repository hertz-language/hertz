# 04 — Independent Hertz runtime architecture

**Status:** Long-term architecture proposal. A general-purpose Hertz runtime is not implemented in v0.0.3.

## Non-negotiable runtime constraint

Hertz executables must not embed, link, bundle, launch, or silently fall back to CPython. The compiler path must not generate C or require a C compiler for Hertz source. Python packages and CPython extension modules are not automatically compatible.

## v0.0.3 process model

The current executable subset has no general-purpose runtime crate. Linux uses glibc CRT startup objects and the native `main` entrypoint. Windows emits `mainCRTStartup`, invokes Hertz `main() -> int`, and calls the Windows `ExitProcess` API. The supported program model is intentionally limited to scalar values, same-module direct calls, control flow, and an integer process exit code.

This minimal process model must not be described as a complete independent runtime.

## Future runtime components

1. Primitive and aggregate value representation.
2. Allocation, ownership, lifetime and reclamation strategy.
3. Strings, numeric types and collections.
4. Error/exception representation and stack traces.
5. Module loading and deterministic initialization.
6. File, process, network and other I/O.
7. Concurrency and async execution model.
8. Versioned native extension ABI and capability boundaries.
9. Platform abstraction, startup and shutdown.

Each component requires an explicit semantic contract, ABI design, tests and platform support before it can be advertised as implemented.

## Python boundary

Python grammar parsing does not imply Python runtime compatibility. Dynamic imports, `eval`/`exec`, reflection, monkey-patching, descriptors, metaclasses, CPython object layout, CPython C API usage, and Python extension modules require explicit migration or native integration strategies. No fallback to CPython is allowed.

## Native libraries

Future Hertz code may bind C, C++, Fortran, CUDA and other native libraries that do not require CPython as their execution runtime. Such bindings require a stable Hertz ABI, explicit ownership rules, error propagation, threading guarantees and versioning.

## Acceptance criteria for a future runtime milestone

- A documented runtime ABI and supported target matrix.
- Runtime tests for allocation, lifetime, values, errors, modules and shutdown.
- Memory-safety and concurrency validation for implemented features.
- Binary dependency inspection proving no CPython linkage.
- Native extension tests validating ABI versioning and ownership.
