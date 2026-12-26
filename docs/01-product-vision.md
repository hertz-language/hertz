# 01 — Product vision

Hertz is a statically typed, ahead-of-time compiled language project designed around Python-inspired developer ergonomics and a native independent runtime.

## Problem

Python's dynamic runtime and ecosystem make it productive, but arbitrary Python semantics are difficult to translate into predictable native code. A compiler cannot promise to preserve all dynamic behavior without a runtime that implements those semantics.

## Product direction

1. Native Hertz source uses .hz and enforced static typing.
2. A .py frontend accepts a documented, statically analyzable subset and lowers it to the same typed IR where semantics align.
3. Hertz compiles to native machine code through a backend-neutral IR.
4. Hertz has an independently implemented runtime and standard library.
5. No Hertz executable embeds, links, bundles, invokes, or falls back to CPython.
6. Python package compatibility is a migration problem, not an automatic import guarantee.
7. CPython-dependent binary extensions do not load directly. CPython-independent native libraries may be reused through the Hertz Native Extension ABI.
8. The Hertz Migration Engine (HME) analyzes dependencies and unsupported runtime/language constructs and assists migration.

## Non-goals for the initial prototype

- Arbitrary Python source compatibility.
- CPython bytecode execution or CPython runtime fallback.
- Loading CPython extension modules directly.
- Claiming production compiler/runtime capability before implementation.
- Unverified performance claims or universal package compatibility.

## Current release

0.0.1 is an experimental specification and repository prototype. It includes a Rust workspace status CLI, architecture proposals, CI scaffolding, a static website, and a VS Code syntax-support extension. It does not include a parser, type checker, native backend, production runtime, stable extension ABI, or HME implementation.
