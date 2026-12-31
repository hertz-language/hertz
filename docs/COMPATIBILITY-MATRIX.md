# Hertz v0.0.6 practical-release compatibility matrix

This document is the human-readable view of [`compatibility-matrix.json`](compatibility-matrix.json), which is the machine-readable source of truth. It separates grammar parsing, static checking, native lowering, runtime execution, standard-library availability, and Python package interoperability.

## Supported native executable subset

| Feature | Parsed | Type checked | Lowered | Native execution | Hertz runtime services |
|---|---:|---:|---:|---:|---:|
| Selected Python-style syntax profile through Hertz-owned Rust parser | Partial / profile-fixture-tested | N/A | N/A | N/A | No |
| Annotated `int` / `bool` functions | Yes | Yes | Yes | Yes | No |
| Annotated and inferred scalar locals | Yes | Yes | Yes | Yes | No |
| Same-module direct function calls | Yes | Yes | Yes | Yes | No |
| Integer `+`, `-`, `*` | Yes | Yes | Yes | Yes | No |
| Supported scalar comparisons | Yes | Yes | Yes | Yes | No |
| `if` / `else`, `while` | Yes | Yes | Yes | Yes | No |
| `main() -> int` entrypoint | Yes | Yes | Yes | Yes | No |
| `float` | Yes | Yes | Yes | Yes | No |
| `Any` | Yes | Yes (explicit dynamic escape hatch) | No | No | No |
| `object` | Yes | Yes (safe top-type assignability) | No | No | No |
| `str`, `bytes` | Yes | Partial type algebra only | No | No | No |
| Collections, executable classes/objects, imported-symbol execution, exceptions, async, generators, comprehensions | Grammar-dependent | No / declaration-only where documented | No | No | No |
| Copy/Move scalar ownership checks | Yes | Partial | MIR verifier subset | Scalar native path only | No |
| Borrowing / NLL / native managed values | Experimental syntax and MIR work | Partial | Partial | No | No |
| I/O and standard library | No API contract | No | No | No | No |
| Package manager, formatter, LSP, test runner | N/A | N/A | N/A | No | No |

“Parsed” means the parser accepts the syntax. It does not imply that the semantic checker understands it or that it can be compiled and executed. “Native execution” means the subset is emitted as a host executable; it does not mean a general-purpose Hertz runtime exists. The current process contract delegates startup and process exit to the host platform.

## Platform and toolchain matrix

| Stage | Linux x86_64 glibc | Linux x86_64 musl | Windows x86_64 |
|---|---|---|---|
| CLI binary | Native GNU target | Static musl target | MSVC target |
| Installer | Shell installer with SHA-256 verification | Same installer detects musl and selects musl archive | PowerShell installer with SHA-256 verification and user PATH update |
| Parser/checker/object emission | Rust-native | Rust-native | Rust-native |
| Native linker for generated programs | GNU ld + glibc startup objects | Not yet supported/verified on musl hosts | MSVC link.exe + Windows SDK kernel32.lib |
| C compiler required for CLI | No | No | No |
| Python/CPython required | No | No | No |
| Hosted validation | Linux CI and local native run | Static artifact build/smoke on Linux runner; Alpine native link/run remains unverified | Windows CI native link/run is the release gate |


## Runtime and package compatibility

Hertz v0.0.6 development does not claim compatibility with Python standard-library modules, third-party Python packages, or CPython native extensions. Package-level compatibility requires explicit versioned integration tests and ABI/runtime support. The package compatibility table is intentionally untested; see the JSON matrix for current details.

## Semantic limitations

- `int` is signed 64-bit two's-complement with wrapping arithmetic, not Python arbitrary precision.
- Boolean conditions are strict `bool`; explicit `Any` can pass static checking for dynamic truthiness, but the native backend rejects it. General Python truthiness is not implemented.
- Integer true division, floor division and modulo are not natively lowered.
- `float` is natively executable for the documented binary64 subset. Strings, bytes, collections, I/O and imported-module execution are not executable.
- The executable entrypoint is `main() -> int` with no parameters.
- Unsupported constructs must produce a diagnostic; there is no Python, CPython, C, GCC or Clang fallback.

The v0.0.4 executable subset remains the native execution baseline, extended in v0.0.6 with the documented binary64 float subset. v0.0.5 added explicit Any/object type semantics and basic local inference; Any and object remain unsupported by native code generation. See `18-v0.0.3-subset-semantics.md` and `19-v0.0.3-release-scope.md` for the historical executable contract.
