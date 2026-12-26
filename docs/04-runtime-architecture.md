# 04 — Independent runtime architecture

## Normative direction

Hertz has an independently implemented runtime. A Hertz executable must not embed, link, bundle, launch, or silently fall back to CPython. This is a core architectural constraint.

The runtime owns Hertz values, allocation and lifetime rules, exceptions, strings, collections, modules, I/O, concurrency primitives, and the standard library. Runtime behavior is specified independently of CPython internals.

## Components

1. Value representation and object model.
2. Allocation, ownership and lifetime management.
3. Strings, numeric types and collections.
4. Exception representation and stack traces.
5. Module loading and package metadata.
6. File, process and network I/O.
7. Concurrency and async execution model.
8. Native Extension ABI and capability boundaries.
9. Platform abstraction and startup/shutdown.

## Python boundary

The .py frontend accepts only a documented subset and lowers supported constructs into Hertz semantics. It does not execute Python bytecode or delegate unsupported operations to CPython. Constructs dependent on CPython object layout, introspection, dynamic code execution, monkey-patching or CPython-specific APIs must be rejected, rewritten, or handled by an approved external service boundary.

Python packages are not automatically importable. Migration requires compatible source translation, a Hertz-native implementation, or a binding to an underlying CPython-independent native library. CPython extension modules do not load directly.

## Native libraries

C, C++, Fortran, CUDA and other native libraries may be reused when they do not require CPython as their execution runtime. Binding layers use the Hertz Native Extension ABI. ABI stability, memory ownership, error propagation, threading and versioning must be specified and tested.

## Acceptance criteria

- A minimal Hertz executable starts without CPython installed.
- Build metadata and dependency inspection prove no CPython linkage or runtime dependency.
- Runtime tests cover allocation, lifetime, errors, module loading and shutdown.
- Native extension tests validate ABI versioning and ownership rules.

## Status

Proposal only. No production runtime or stable ABI is implemented in 0.0.1.
