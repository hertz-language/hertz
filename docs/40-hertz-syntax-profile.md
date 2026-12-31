# Hertz Python-style syntax profile

## Purpose

Hertz is an independent, strictly statically typed programming language implemented in Rust. Its source syntax is based on Python, but Hertz does **not** aim to implement all Python syntax, Python's dynamic object model, CPython runtime behavior or third-party Python package compatibility.

Python 3.14 is a reference baseline for selected syntax forms. It is not a promise of complete Python 3.14 grammar compatibility.

This document defines the initial v0.0.5 syntax and semantic profile. Parser acceptance, static type checking, IR lowering and native execution are separate capabilities.

## Type policy

- Strict static typing is the default.
- Every function parameter and return type requires an explicit annotation.
- A local variable may omit its annotation when its initializer has one unambiguous, supported static type.
- An inferred local keeps that type; incompatible reassignment is an error.
- An unresolved or uninferable value is an error. It is never silently treated as Any.
- Any is a predeclared Hertz type name and the explicit dynamic escape hatch. No import is required. Any is never inferred.
- Any is permissive in static assignment and operation checking, similar to TypeScript any. Ownership and move/borrow checks still apply.
- object is a safe top type. It accepts statically known values but does not disable checking. Type-specific operations require narrowing; general narrowing is not implemented yet.
- Native code generation currently rejects Any and object because their dynamic/object runtime representations are not implemented.

## Initial parser and semantic profile

| Construct | Parser | Static semantics / lowering | Native execution |
|---|---|---|---|
| Module containing function definitions | Supported | Supported | Supported subset only |
| Function definitions | Supported | Supported when parameters and return are annotated | Supported subset only |
| Positional-or-keyword parameters without defaults | Supported | Supported | Supported subset only |
| Local annotated assignment | Supported | Supported for implemented scalar types | Supported subset only |
| Local inference from scalar initializer | Supported | Supported for literals, names, unary/binary, comparison and boolean expressions | Supported subset only |
| Assignment to an existing local | Supported | Strictly type-checked | Supported subset only |
| Return and pass | Supported | Supported | Supported subset only |
| If/else | Supported | Supported | Supported subset only |
| While loops | Supported | Supported | Supported subset only |
| Positional direct function calls | Supported | Supported for known signatures and implemented built-ins | Supported subset only |
| Integer, float, bool, string and None literals | Supported | Partial; integer and bool have the strongest backend support | Partial |
| Arithmetic, comparisons, boolean expressions | Supported | Supported subset | Partial |
| Any annotation and propagation | Supported | Explicit static escape hatch | Rejected by current backend |
| object annotation | Supported | Safe top-type assignability; narrowing pending | Rejected by current backend |
| Class definitions | Supported by parser | Rejected by current semantic frontend | No |
| Decorators | Supported by parser | Rejected by current semantic frontend | No |
| Async functions, defaults, generics, variadics, keyword-only parameters | Partial parser coverage | Rejected by current semantic frontend | No |
| Imports and modules | Parser coverage is partial | Module/import resolution is not implemented | No |
| For loops, exceptions, context managers, pattern matching, generators, lambdas, comprehensions, f-strings | Not in the current profile | Not implemented | No |

The table is intentionally conservative. A parser test does not promote a feature to type-checked or executable status.

## Examples

### Strict function signature with inferred local

~~~python
def calculate_total(price: float, quantity: int) -> float:
    total = price * quantity
    return total
~~~

The compiler infers total as float. The function parameter and return annotations remain mandatory.

### Incompatible reassignment

~~~python
def main() -> int:
    count = 42
    count = "forty-two"
    return count
~~~

This is rejected because count was inferred as int and cannot later receive a str.

### Explicit dynamic escape hatch

~~~python
def echo(value: Any) -> Any:
    result = value + 1
    return result
~~~

Any is explicit and propagates through supported expressions. This example can pass the semantic type checker, but the current native backend rejects it until Hertz defines and implements a dynamic runtime representation and ABI.

### Safe top type

~~~python
def identity(value: object) -> object:
    return value
~~~

object accepts a statically known value but does not authorize unchecked member access or operations. Narrowing support is a future type-system milestone.

## Explicit non-goals

The initial profile does not promise:
- Full Python 3.14 grammar or standard-library coverage.
- CPython execution, embedding, C API or extension-module compatibility.
- Dynamic monkey-patching, arbitrary runtime type mutation or unrestricted reflection.
- Implicit Any or automatic conversion of unknown types into Any.
- Native execution of Any/object values before their runtime representation and ownership behavior are specified.
- Automatic compatibility with pure-Python or binary Python packages.

## Profile evolution

A syntax addition requires:
1. A language proposal and explicit syntax/semantic decision.
2. Positive and negative parser fixtures.
3. Static typing and ownership tests.
4. IR and backend capability updates.
5. Documentation and compatibility-matrix changes.

Features must be promoted independently through parser, type checker, lowering, native execution and runtime support. Unsupported syntax must produce a diagnostic; it must never be silently ignored or delegated to Python.
