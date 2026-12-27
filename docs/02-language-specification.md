# 02 — Hertz language specification

**Status:** Python-syntax direction accepted. v0.0.3 defines an experimental, strictly typed executable subset; broader language semantics are future work.

## Normative syntax direction

- Canonical Hertz source uses `.hz` files.
- Source syntax follows Python 3.14 grammar; the current parser is a Rust-native Ruff parser adapter configured for that grammar version.
- `.py` is accepted as an input/migration extension, not as a promise of arbitrary Python compatibility.
- Hertz uses Python syntax forms such as `def`, `return`, `if`, `while`, annotations, and indentation. Proprietary `fn`, `let`, `struct`, `trait`, or `impl` syntax is not part of the source language.
- Parser acceptance, type checking, native lowering, runtime behavior, standard-library support and package compatibility are separate capabilities.
- Unsupported constructs must produce diagnostics. They must never silently become dynamic values or execute through Python/CPython fallback.

## v0.0.3 executable contract

The current executable subset is documented precisely in `18-v0.0.3-subset-semantics.md` and `19-v0.0.3-release-scope.md`. It includes annotated scalar functions, `int`/`bool` locals and assignments, direct same-module calls, integer addition/subtraction/multiplication, supported scalar comparisons, `if`/`else`, `while`, and returns. Executables require `main() -> int` with no parameters.

## Static type policy

Hertz is strictly statically checked. No implicit `Any`, dynamic escape hatch, or unresolved type fallback is permitted. Type inference may be introduced only when the compiler can prove a unique type. Public and cross-module signatures will require stable, explicit contracts as module support is added.

Python `int` is arbitrary precision. Hertz v0.0.3 `int` is signed 64-bit two's-complement with wrapping arithmetic; it is not semantically interchangeable with Python `int`. See the subset semantics document.

## Compilation and implementation boundary

Hertz compilation transforms accepted source into a native executable through parsing, semantic analysis, verified intermediate representations, native code generation and platform linking. This is a conceptual language-toolchain boundary, not a commitment to a specific compiler backend, object format, linker or host ABI.

Backend, linker and platform implementation choices belong in the compiler architecture documentation and the release-specific compatibility matrix, not in the language specification. Generated Hertz programs must not embed, link, bundle, invoke or fall back to CPython. The native compilation path must not silently delegate Hertz source execution to another language runtime.

## Runtime boundary

v0.0.3 does not contain a general-purpose Hertz runtime or standard library. The current executable subset uses platform process startup and exit facilities. Strings, collections, heap allocation, exceptions, object behavior, I/O, modules, concurrency, and other runtime services are deferred.

## Compatibility policy

The machine-readable capability record is `compatibility-matrix.json`; the human-readable view is `COMPATIBILITY-MATRIX.md`. No unqualified “Python-compatible” or “full Python 3.14 support” claim is permitted. The current parser dependency is not a Hertz-owned parser and full grammar differential conformance remains future work.


## Versioned compatibility and evolution policy

See `22-language-compatibility-and-evolution.md` for the normative capability vocabulary, grammar-version policy, known v0.0.3 semantic deviations, compatibility dimensions, and change-control rules. The machine-readable compatibility matrix carries these classifications for tooling. The current release remains explicitly experimental; this policy does not upgrade the parser adapter into a Hertz-owned frontend or imply full Python conformance.
