# 03 — Hertz static type system

**Status:** Initial type algebra and restricted scalar checker are implemented. The full type system below is a staged design, not a claim about v0.0.3 support.

## Invariants

- Hertz source is statically checked; ambiguous or unresolved values never silently become `Any`.
- Type inference is permitted only when the compiler can establish one unambiguous type.
- Type checking must precede native lowering. Unsupported or ill-typed constructs are rejected rather than dynamically executed.
- Parser acceptance is independent from type-checker support.
- Python annotations are input syntax, not proof that the source has Python runtime semantics.

## v0.0.3 implemented subset

| Type / construct | v0.0.3 status | Notes |
|---|---|---|
| `int` | Executable | Signed 64-bit two's-complement wrapping arithmetic; not Python arbitrary precision |
| `bool` | Executable | Strict boolean conditions; no Python truthiness |
| `None` | Limited semantic representation | Not a native executable entrypoint return type |
| `float` | Type-algebra foundation only | No native lowering |
| `str` / `bytes` | Type-algebra foundation only | No native representation or runtime |
| Annotated functions | Executable subset | Supported scalar parameters and return types |
| Local variables / assignment | Executable subset | Explicit annotation and initialization |
| Direct function calls | Executable subset | Same-module, positional arguments |
| Collections, classes, unions, generics, protocols | Deferred | Not supported by the v0.0.3 checker/backend contract |
| Dynamic `Any` / `PyObject` | Not supported | No implicit or explicit dynamic runtime escape hatch in this milestone |

## Type families planned for later milestones

Future work may introduce fixed-width signed/unsigned integers, arbitrary-precision integers, IEEE floating point, strings/bytes, collections, tuples, optional/union types, callable types, nominal types, generics, protocols and explicit foreign/native ABI types. Each family requires a documented representation, operations, conversion rules, ownership/lifetime rules and conformance tests before it is considered supported.

## Integer semantics

Python `int` is arbitrary precision. Hertz v0.0.3 uses signed 64-bit two's-complement integer values with wrapping add/subtract/multiply in the current backend. This is a deliberate Hertz semantic difference, not a Python-compatible optimization. A future arbitrary-precision type must be separately specified and implemented.

## Dynamic interoperability

There is no CPython object representation, `PyObject` bridge, or CPython extension loading in v0.0.3. Future native interop must use an explicit, versioned ABI for CPython-independent libraries. It must specify ownership, allocation, error propagation, callbacks, threading and versioning.

## Deferred type-system work

Generic constraints, overload resolution, flow-sensitive narrowing, complete definite-assignment analysis, module/class scopes, closures, type stubs, structural protocols, union narrowing and broad inference remain future work. They must not be inferred from the existence of the initial type algebra.
