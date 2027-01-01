# Hertz v0.0.6 development compatibility matrix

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
| `float` | Yes | Yes | Yes | Yes (machine-readable matrix; hosted gates pending) | No |
| `Any` | Yes | Yes (explicit dynamic escape hatch) | No | No | No |
| `object` | Yes | Yes (safe top-type assignability) | No | No | No |
| `str`, `bytes` | Yes | Partial type algebra and Rust runtime value primitives | No source-to-native lowering | No | Rust-internal only |
| Collections | Grammar-dependent | Runtime primitives internal; source checking partial | No source-to-native lowering | No | Rust-internal only |
| Class declarations | Yes | Declaration/annotation checks partial | No | No | No |
| Imports/modules | Yes | Graph/export checks partial; imported names not injected into call-site scopes | No | No | No |
| Exceptions, async, generators, comprehensions | Grammar-dependent | No | No | No | No |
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

Hertz v0.0.6 is experimental and does not claim compatibility with Python standard-library modules, third-party Python packages, or CPython native extensions. Runtime primitives present in Rust are not source-level APIs until generated-code ABI and module integration are verified. Package-level compatibility requires explicit versioned integration tests and ABI/runtime support. The package compatibility table is intentionally untested; see the JSON matrix for current details.

## Semantic limitations

- `int` is signed 64-bit two's-complement with wrapping arithmetic, not Python arbitrary precision.
- Boolean conditions are strict `bool`; explicit `Any` can pass static checking for dynamic truthiness, but the native backend rejects it. General Python truthiness is not implemented.
- Integer true division, floor division and modulo are not natively lowered.
- `float` is recorded as native-lowered/executable in the machine-readable v0.0.6 matrix; hosted qualification remains pending. Strings, collections, I/O and imports are not yet qualified as complete source-to-native features.
- The executable entrypoint is `main() -> int` with no parameters.
- Unsupported constructs must produce a diagnostic; there is no Python, CPython, C, GCC or Clang fallback.

The v0.0.6 machine-readable matrix is authoritative for staged capability status. Internal Rust runtime primitives, class declaration checks and module graph inspection do not imply Hertz-source execution. Any and object remain unsupported by native code generation. See `18-v0.0.3-subset-semantics.md` and `19-v0.0.3-release-scope.md` for the historical executable contract.


## v0.0.6 implementation boundary

- Rust runtime types for strings, bytes and selected collections do not mean these features are fully lowered from Hertz source or linked into native programs.
- TCP/HTTP helpers are internal Rust APIs. There is no stable generated-code ABI exposing networking to Hertz source.
- Module graph and class declaration facilities are partial. Imported symbols are not yet injected into semantic call-site scopes; cross-module native linking and class instances/constructors/dispatch remain incomplete.
- Ownership MIR has move/borrow/liveness/drop foundations, but full soundness and native ownership/drop ABI remain incomplete.
- Some authored tests are explicitly marked unexecuted in `task.md`; source presence and authored tests are not release evidence.
- Windows hosted native qualification and actual clean-environment artifact installation remain required. A musl CLI artifact does not establish generated Hertz program linking on musl.

## Evidence rule

Promote a capability only when the exact release commit passes source tests, native compile/link/run tests and each declared target's hosted qualification. A Rust runtime unit test does not prove Hertz source-level feature support.

## Implementation references

The phase boundaries above can be audited against these v0.0.6 implementation entry points:

- Lexing, parsing and AST construction: [lexer.rs](../crates/hertz-parser/src/lexer.rs), [parser.rs](../crates/hertz-parser/src/parser.rs), [ast.rs](../crates/hertz-parser/src/ast.rs).
- Static semantic analysis and current module/class/ownership foundations: [semantic lib.rs](../crates/hertz-semantic/src/lib.rs), [module_graph.rs](../crates/hertz-semantic/src/module_graph.rs), [classes.rs](../crates/hertz-semantic/src/classes.rs), [ownership.rs](../crates/hertz-semantic/src/ownership.rs).
- MIR definitions, verification and lowering: [MIR lib.rs](../crates/hertz-mir/src/lib.rs), [lower.rs](../crates/hertz-mir/src/lower.rs).
- Native code generation and host linking: [codegen lib.rs](../crates/hertz-codegen/src/lib.rs), [linker lib.rs](../crates/hertz-linker/src/lib.rs).

These links identify the implementation layers to inspect; they are not feature-completion evidence. The evidence rule above still requires tests and native execution for every claimed supported capability.
