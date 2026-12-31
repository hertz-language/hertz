# Getting started with Hertz

Hertz is an experimental Rust-implemented compiler for a strictly statically typed language with a selected Python-style syntax profile. It is not a complete Python implementation. Read the [compatibility matrix](COMPATIBILITY-MATRIX.md) before relying on language features.

## 1. Install prerequisites

Use the [installation guide](INSTALL.md) for the supported development targets:
- Linux x86_64: rustup, GNU ld and glibc development startup objects.
- Windows x86_64: rustup, MSVC linker and Windows SDK.

The repository pins Rust 1.100.1 in `rust-toolchain.toml`.

## 2. Build the compiler

```sh
cargo build --workspace --release
```

The v0.0.4 release CLI is named `hz`; the historical v0.0.3 release predates this rename.

## 3. Create a Hertz source file

Save as `hello.hz`:

```python
def main() -> int:
    answer: int = 40 + 2
    return answer
```

This is Python syntax. Hertz does not add a custom function or block declaration syntax.

## 4. Parse, check and run

```sh
hz parse hello.hz
hz check hello.hz
hz compile hello.hz
hz run hello.hz
```

The generated program exits with status 42. A non-zero process exit status is the program's return value, not necessarily a compiler failure.

## 5. Understand limitations

The current native subset supports annotated scalar functions, `int` and `bool` locals, direct same-module calls, selected integer arithmetic/comparisons, `if/else`, `while` and returns. It does not provide a general-purpose runtime, standard library, classes, imports, strings, collections, exceptions or async execution.

The Spectrum package commands, formatter, linter, test runner and LSP are planned and are not implemented. See the [CLI command reference](15-cli-command-reference.md), [release scope](19-v0.0.3-release-scope.md) and [roadmap](../ROADMAP.md).
