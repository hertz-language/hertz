# Hertz

Hertz is an experimental statically typed, Python-oriented language project. The first executable prototype provides an indentation-aware `.hz` frontend and an independent Rust interpreter.

> **Status: prototype 0.0.1.** The current CLI parses and executes a documented subset of `.hz`; it does not yet generate native machine code. It is not a production language or a general Python compiler.

## Implemented subset

- Indentation-based `fn` declarations and `main` entry point.
- Typed parameters and locals: `i32`, `i64`, `bool`, `str`, `None`.
- Integer arithmetic and comparisons, boolean equality, string concatenation.
- Function calls, `print`, `return`, `if/else` and `while`.
- Checked integer overflow, `i32` bounds, division-by-zero, recursion and loop limits.
- Syntax validation and source-positioned diagnostics.

## Example

```hertz
fn main() -> i32:
    let answer: i32 = add(19, 23)
    print("The answer is")
    print(answer)
    return 0

fn add(left: i32, right: i32) -> i32:
    return left + right
```

Run it:

```sh
cargo run -- run examples/hello.hz
cargo run -- check examples/hello.hz
cargo test --workspace --all-features
```

## Explicit non-goals of this prototype

Native code generation, optimization IR, standalone native executables, modules/imports, classes, generics, async, Python frontend, package manager, formatter, LSP, debugger, HME and ecosystem runtime adapters are not implemented. The interpreter is a stepping stone for executable language semantics, not evidence that those features exist.

## Runtime policy

Hertz executables must not embed, link, bundle, invoke, or fall back to CPython. The current Rust interpreter follows that policy.

## Specification

See `docs/02-language-specification.md` and `docs/03-type-system.md`. The implemented subset below is normative for this prototype; broader proposals remain future work.
