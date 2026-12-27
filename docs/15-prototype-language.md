# Hertz v0.0.1 bootstrap implementation status

## Syntax

Source uses Python 3.14 grammar and `.hz` extension. The frontend invokes Python's `ast.parse(..., feature_version=(3, 14))`. It can recognize syntax across the selected Python grammar before Hertz semantic checks run.

## Executable subset

The bootstrap native backend currently supports annotated top-level functions; scalar types `int`, `float`, `bool`, `str`, `None`; annotated local declarations; assignment to declared locals; returns; defined function calls; scalar arithmetic; simple comparisons; boolean `and`/`or` on bool values; `if`/`else`; `while`; `pass`; and constrained `print`, `str`, `int`, `float`, `bool` builtins.

The compiler rejects unsupported constructs rather than delegating execution to Python. Examples include imports, module-level executable statements, classes, collection values, for loops, comprehensions, generators, exceptions, decorators, default/keyword-only arguments, async, reflection, metaclasses, and dynamic code execution.

## Toolchain

- Rust CLI: command-line interface and process orchestration.
- Python 3.14 AST: compile-time grammar/parser dependency for this bootstrap.
- C11 source generation: temporary native backend.
- System C compiler: produces standalone executable.

Generated executables do not require Python or link against CPython. They still depend on the platform C runtime and are not yet backed by the final Hertz runtime.

## Commands

- `hertz check file.hz`
- `hertz compile file.hz`
- `hertz run file.hz`

## Release caveat

This is an executable proof-of-concept for a restricted statically typed subset, not a full Python compiler or fully compatible Python runtime. The 0.0.1 tag remains the original repository bootstrap; these changes should ship under a new patch version after review and CI.
