# Hertz static type system

**Language policy:** Hertz is a strictly statically typed language with Python-style syntax. It is not intended to implement all Python syntax or Python runtime behavior.

## Core rules

1. Every function parameter and return type must have an explicit annotation.
2. Local variables may omit annotations when their type can be inferred unambiguously from the initializer.
3. An inferred local retains that type. Later incompatible assignments are compile-time errors.
4. An unresolved type is an error. The compiler never silently converts an unknown type into Any.
5. Any is the only explicit dynamic escape hatch. It is a predeclared Hertz type name, requires no import, and is never inferred.
6. Any is permissive for static assignment and operation checking, like TypeScript any / Python typing.Any. Its use is visible in source and should be minimized.
7. object is a predeclared safe top type, not a dynamic escape hatch. It accepts statically known values but type-specific operations require narrowing; general narrowing is not implemented yet.
8. Ownership and borrowing rules apply to Any values. Dynamic typing never disables move/borrow checking.
9. Type checking, typed IR lowering and native backend support are separate. A type-correct Any value may still be rejected by a backend that does not implement its dynamic representation.

## Examples

### Explicit function signatures and inferred locals

~~~python
def calculate_total(price: float, quantity: int) -> float:
    total = price * quantity
    return total
~~~

The compiler infers total as float. Function parameters and the return type remain explicitly annotated.

### Strict assignment checking

~~~python
def main() -> int:
    count = 42
    count = "forty-two"  # compile-time type error
    return count
~~~

The first assignment fixes count as int. A later str assignment is rejected.

### Explicit dynamic escape hatch

~~~python
def echo(value: Any) -> Any:
    result = value + 1
    return result
~~~

Within the supported expression forms, Any opts this value and operations involving it out of ordinary static type verification. Any propagates through expressions unless a typed boundary constrains it. The compiler must not infer Any for an unannotated or unresolved value.

### Any versus object

~~~python
def dynamic(value: Any) -> Any:
    return value + 1

def identity(value: object) -> object:
    return value
~~~

Any permits unchecked operations within the supported expression forms. object does not; it currently supports safe assignment and identity flow, while narrowing remains future work.

## Current implementation status

The current compiler implements a restricted scalar type checker. The type algebra recognizes Any, Any compatibility is modeled in semantic checking, and simple local inference is implemented for supported scalar expressions. Native dynamic-value representation and Any code generation are not implemented; the native backend rejects Any explicitly. The semantic frontend consumes the Hertz-owned AST. The parser remains intentionally limited to the selected source profile.

| Capability | Status |
|---|---|
| Strict scalar type checking | Implemented for the documented subset |
| Explicit Any type algebra | Implemented |
| Any static compatibility | Implemented for supported semantic IR |
| Any native runtime representation | Not implemented |
| Any native code generation | Rejected explicitly |
| Inferred scalar local declarations | Implemented for supported expressions |
| Function parameter/return annotations | Required |
| object as safe top type | Implemented in type algebra |
| object narrowing | Not implemented |
| Full generic / union / protocol system | Planned |

## Integer semantics

Hertz currently uses signed 64-bit two's-complement integer values with wrapping arithmetic in the supported backend. This is a deliberate Hertz semantic choice, not Python arbitrary-precision integer behavior.

## Dynamic interoperability

Any is a Hertz type-system escape hatch, not a CPython object or PyObject bridge. Hertz does not embed CPython, invoke Python as a fallback, or load CPython extensions. A future dynamic runtime representation must define allocation, ownership, runtime checks, error propagation and ABI stability before Any values can be natively executed.

## Deferred type-system work

Generic constraints, overload resolution, flow-sensitive narrowing, complete definite-assignment analysis, module/class scopes, closures, type stubs, structural protocols, union narrowing, object narrowing and broad inference remain future work. Each feature requires a specification, positive and negative tests, ownership rules and a backend capability entry.
