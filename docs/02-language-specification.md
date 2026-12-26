# 02 — Language specification (proposal)

**Status:** Draft. Syntax and semantics below require prototypes and review.

## Source files
- Hertz source extension: .hz (proposed).
- Python source remains .py.
- Python files must not be silently reinterpreted as Hertz.

## Design direction
Hertz should feel familiar to Python developers. Prefer indentation-based blocks, Python-like declarations, imports, control flow, functions, classes, exceptions and async syntax. Do not claim full Python syntax compatibility until a grammar and conformance suite prove it.

## Illustrative syntax

```python
from math import sqrt

def distance(x1: f64, y1: f64, x2: f64, y2: f64) -> f64:
    dx: f64 = x2 - x1
    dy: f64 = y2 - y1
    return sqrt(dx * dx + dy * dy)

def main() -> None:
    print(distance(0.0, 0.0, 3.0, 4.0))
```

This is illustrative syntax, not a claim that the current repository compiles it.

## Proposed core features
- Functions, variables, branches and loops.
- Modules and package imports.
- Classes and methods.
- Exceptions with Python-inspired semantics.
- Async functions and await.
- Generics, unions, protocols and type aliases.
- Fixed-width numeric primitives alongside Python-compatible arbitrary-precision int.
- Explicit interop types for Python values.
- Deterministic diagnostics with source spans.

## Compatibility rules to decide
A Python-like surface syntax does not automatically imply identical Python semantics. The specification must explicitly decide behavior for:
- Evaluation order and truthiness.
- Integer overflow and conversions.
- Equality, identity and hashing.
- Operator overloading.
- Descriptors and properties.
- Class creation, inheritance and metaclasses.
- Iteration and generators.
- Exceptions and traceback behavior.
- Imports and module initialization.
- Reflection and dynamic attribute access.
- Numeric precision and floating-point behavior.

## Native compilation model
The compiler should reject statically invalid Hertz constructs before code generation. It may generate calls into the Python runtime at explicit dynamic boundaries. Native code must not assume a Python object has a primitive representation unless a valid type proof and guard exist.

## Open questions
1. Is Hertz a strict typed subset of Python syntax or an independent Python-inspired language?
2. Which constructs can appear in Hertz files but remain dynamically typed?
3. Are implicit numeric conversions allowed?
4. What is the ownership/lifetime model for native values and Python references?
5. How are Python exceptions represented across native boundaries?
6. How are Python packages' type stubs selected and validated?
