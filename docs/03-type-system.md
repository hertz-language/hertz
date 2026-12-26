# 03 — Type system (proposal)

## Objectives
- Static checking for Hertz code.
- Familiarity with Python annotation conventions.
- Sufficient type information for native code generation.
- Safe, explicit interaction with dynamic Python objects.
- Interoperation with .pyi stubs and package typing metadata.

## Proposed type families

| Family | Proposed examples | Notes |
|---|---|---|
| Boolean | bool | Boolean semantics must be specified |
| Integers | i8, i16, i32, i64, unsigned equivalents | Fixed-width; overflow policy required |
| Python integer | int / PyInt pending naming | Arbitrary precision; Python-compatible |
| Floating point | f32, f64 | IEEE behavior and conversions |
| Text | str | Interop with Python strings |
| Bytes | bytes | Python-compatible bytes |
| Collections | list[T], dict[K, V], set[T] | Decide native versus Python-backed representations |
| Tuples | tuple[T, ...] | Fixed and variadic forms |
| Optional | T or None | Nullable value representation |
| Union | T or U | Tagged or boxed representation |
| Functions | Callable[[A], B] | Calling convention and closures |
| Dynamic Python | PyObject | Reference to a Python object |
| Generics | TypeVar, parameterized types | Monomorphization or runtime representation TBD |
| Protocols | Structural contracts | Static checking and Python runtime behavior differ |

## Python integer distinction
Python int is arbitrary precision. Hertz fixed-width integers such as i64 are not equivalent. The compiler must never silently substitute an i64 for a Python integer where overflow or identity semantics can be observed.

## Inference
Inference may derive local types from literals, expressions, control-flow and function signatures. Public API boundaries should have explicit or exported signatures to make inter-module compilation stable.

## Dynamic interop
Python values should enter Hertz through an explicit dynamic type such as PyObject. Operations on such values use Python semantics unless narrowed by a valid checked conversion. A failed guard must raise the appropriate error or use a defined generic path; it must not produce incorrect native behavior.

## Type stubs
- Read existing .pyi files where possible.
- Read py.typed package markers and typing metadata.
- Allow external Hertz stub packages without modifying third-party source.
- Track stub version and dependency version.
- Do not assume annotations in Python libraries are correct or complete.

## Open questions
- Variance and bounds for generics.
- Protocol runtime checks.
- Nullability and None behavior.
- Integer overflow semantics.
- Mutability and alias analysis.
- Ownership model for native values.
- How overloads and decorators affect compiled signatures.
