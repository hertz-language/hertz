# 02 — Language specification

**Status:** Python-syntax direction accepted; executable semantics and full native support are incremental.

## Normative syntax direction

- Hertz source files use `.hz` and Python 3.14 grammar.
- Hertz uses Python spellings and structure: `def`, `class`, `return`, `if`, `for`, `while`, `try`, `async`, annotations, decorators, comprehensions and Python-style imports.
- There is no Hertz-specific `fn`, `let`, `struct`, `trait`, or `impl` syntax.
- The compiler parses the full selected Python grammar, then performs Hertz static semantic/type validation.
- Parsing a construct does not imply the compiler can execute it. Unsupported constructs receive deterministic diagnostics.
- `.py` is a Python migration/input format; `.hz` is canonical Hertz source.

## Type and semantic policy

Hertz is statically checked. Type inference is allowed only when the compiler can prove a unique type. Ambiguous or dynamic values do not silently become `Any`. Python `int` is arbitrary precision; a fixed-width native integer is not interchangeable with Python `int`. The bootstrap backend currently has a documented signed 64-bit limitation.

## Compiler pipeline

Python 3.14 parser -> Python AST -> source mapping and symbol resolution -> Hertz semantic/type validation -> typed IR -> native backend -> independent Hertz runtime.

The current bootstrap parser uses Python 3.14's `ast` module at compile time. The current backend emits C11 and uses a system C compiler as a temporary implementation. Neither is the final self-hosted frontend or production backend.

## Runtime independence

Generated Hertz executables must not embed, link, bundle, invoke, or fall back to CPython. CPython-dependent packages and extensions are not automatically loadable. CPython-independent native libraries may be integrated through a future Hertz ABI.

## Python grammar versus executable compatibility

The grammar frontend accepts the selected Python 3.14 grammar. The native executable subset is narrower and reported separately. Compatibility is measured across syntax, type checking, semantics, dependencies, runtime independence, and behavioral test parity; it must not be reduced to one unqualified percentage.
