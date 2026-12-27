# Hertz v0.0.4 compatibility matrix

This document is the human-readable view of [`compatibility-matrix.json`](compatibility-matrix.json), which is the machine-readable source of truth. It separates grammar parsing, static checking, native lowering, runtime execution, standard-library availability, and Python package interoperability.

## Supported native executable subset

| Feature | Parsed | Type checked | Lowered | Native execution | Hertz runtime services |
|---|---:|---:|---:|---:|---:|
| Python 3.14 grammar through pinned Ruff parser | Partial / fixture-tested | N/A | N/A | N/A | No |
| Annotated `int` / `bool` functions | Yes | Yes | Yes | Yes | No |
| Annotated local variables and assignment | Yes | Yes | Yes | Yes | No |
| Same-module direct function calls | Yes | Yes | Yes | Yes | No |
| Integer `+`, `-`, `*` | Yes | Yes | Yes | Yes | No |
| Supported scalar comparisons | Yes | Yes | Yes | Yes | No |
| `if` / `else`, `while` | Yes | Yes | Yes | Yes | No |
| `main() -> int` entrypoint | Yes | Yes | Yes | Yes | No |
| `float` | Yes | Yes | Yes (MIR payload only) | No | No |
| `str`, `bytes` | Yes | Partial type algebra only | No | No | No |
| Collections, classes, imports, exceptions, async, generators, comprehensions | Grammar-dependent | No | No | No | No |
| I/O and standard library | No API contract | No | No | No | No |
| Package manager, formatter, LSP, test runner | N/A | N/A | N/A | No | No |

“Parsed” means the parser accepts the syntax. It does not imply that the semantic checker understands it or that it can be compiled and executed. “Native execution” means the subset is emitted as a host executable; it does not mean a general-purpose Hertz runtime exists. The current process contract delegates startup and process exit to the host platform.

## Platform and toolchain matrix

| Stage | Linux x86_64 | Windows x86_64 |
|---|---|---|
| Parser/checker/object emission | Rust-native; no Python or C compiler | Rust-native; no Python or C compiler |
| Native linker | GNU `ld` + glibc startup objects | MSVC `link.exe` + Windows SDK `kernel32.lib` |
| C compiler required | No | No |
| Python/CPython required | No | No |
| Process contract | System CRT startup + Hertz `main() -> int`; no general Hertz runtime services | Generated `mainCRTStartup` calls Hertz `main()` then `ExitProcess`; no general Hertz runtime services |
| Hosted validation | Linux CI and local native run | Windows CI native link/run is the release gate |

## Runtime and package compatibility

Hertz v0.0.4 does not claim compatibility with Python standard-library modules, third-party Python packages, or CPython native extensions. Package-level compatibility requires explicit versioned integration tests and ABI/runtime support. The package compatibility table is intentionally untested; see the JSON matrix for current details.

## Semantic limitations

- `int` is signed 64-bit two's-complement with wrapping arithmetic, not Python arbitrary precision.
- Boolean conditions are strict `bool`; Python truthiness is not implemented.
- Integer true division, floor division and modulo are not natively lowered.
- `float`, strings, collections, I/O and imports are not executable.
- The executable entrypoint is `main() -> int` with no parameters.
- Unsupported constructs must produce a diagnostic; there is no Python, CPython, C, GCC or Clang fallback.

The v0.0.3 executable subset remains the native execution baseline. v0.0.4 adds compiler foundations and MIR representation; it does not widen the native executable subset. See `18-v0.0.3-subset-semantics.md` and `19-v0.0.3-release-scope.md` for the historical executable contract.
