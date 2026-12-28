# Changelog

All notable Hertz changes are recorded here.

## [0.0.6] — 2026-12-29

### Release Status
- Planned runtime and networking milestone only; not released. See `docs/runtime-0.0.6-target.json` and RFC 0001 for required implementation and acceptance gates.
- Do not create tag `v0.0.6` until Hertz source programs can import the standard library, bind to loopback, accept and answer real HTTP requests on all claimed targets.

### Planned
- Versioned generated-code runtime ABI with explicit ownership and error contracts.
- Hertz-source standard library for strings/bytes/collections, imports, JSON and URL parsing.
- Synchronous TCP listener/stream APIs and HTTP/1.1 parsing/serialization for Linux x86_64 and Windows x86_64.
- Real Hertz-source loopback network and HTTP conformance tests.

## [0.0.5] — 2026-12-27

### Added
- Explicit Any type-algebra support as an opt-in dynamic escape hatch; Any is never inferred.
- Basic scalar local type inference for the supported semantic subset.
- Strict inferred-local reassignment checks and diagnostics for local values whose type cannot be inferred.

### Changed
- Hertz language direction is a strictly statically typed language with a selected Python-style syntax profile, not a complete Python implementation.
- Function parameters and return types require explicit annotations.
- object remains distinct from Any; it does not disable static checking.

### Limitations
- The public parser and semantic lowering now use the Hertz-owned Rust lexer, parser and AST for the selected syntax profile; Ruff parser dependencies are removed.
- Any is recognized and checked by the semantic type system, but has no native dynamic representation or code generation. Native compilation rejects Any explicitly.
- The syntax profile, type checker, runtime and backend remain experimental and only partially implemented.
- Linux glibc/musl and Windows installer scripts and the CLI self-updater are implemented for the x86_64 release artifacts; distribution packages such as deb/rpm/AppImage and signed release artifacts remain future work.

## [0.0.4] — 2026-12-27

### Added
- Structured, source-aware parser and compiler diagnostics with text and JSON CLI output.
- Typed semantic-IR-to-MIR lowering for the documented subset, including locals, calls, scalar literals, branches, loops and short-circuit booleans.
- IEEE-754 binary64 literal payload preservation in MIR.
- Mandatory MIR verification at backend boundaries, including function-wide SSA identifier uniqueness and entry-reachable control-flow validation.
- `hz` CLI command surface and Linux x86_64 / Windows x86_64 release packaging with SHA-256 checksums.

### Changed
- Native code generation consumes verified MIR rather than lowering semantic IR directly.
- Compiler package and executable version are advanced to 0.0.4; the executable is named `hz`.
- The supported Python-syntax subset and its semantic/runtime limitations are documented independently.

### Fixed
- Reject malformed MIR before native object emission.
- Reject unsupported float native code generation explicitly rather than silently lowering or miscompiling it.
- Prevent duplicate SSA identifiers across blocks and orphan basic blocks from passing MIR verification.

### Limitations
- Hertz source uses Python 3.14 syntax; the parser remains a Ruff Rust adapter with representative grammar fixtures, not a Hertz-owned parser or complete differential conformance suite.
- Native execution remains restricted to the documented signed-64-bit `int` / strict `bool` subset. Float payloads are preserved in MIR but are not natively emitted.
- No general-purpose Hertz runtime, ownership-aware runtime ABI, standard library, module loader, package manager, formatter, linter, test runner, LSP or CPython compatibility is included.
- Linux native linking requires GNU `ld` and glibc development startup objects. Windows native linking requires MSVC `link.exe` and the Windows SDK.
- Shared/mutable borrow lifetime analysis, expression-level source maps and broad Python semantic compatibility remain future work.

### Release Status
- The `v0.0.4` tag triggers the Linux x86_64 and Windows x86_64 build, smoke-test, archive and checksum workflow; GitHub Release publication occurs only after both platform jobs succeed.

## [0.0.3] — 2026-12-27

### Added
- Rust-native Python 3.14 grammar parser adapter.
- Strict static checking for a documented scalar subset.
- Cranelift native object generation and Linux/Windows x86_64 linker integrations.
- `hertz doctor` for platform linker and SDK prerequisite diagnostics.
- Machine-readable capability matrix, release scope, subset semantics and installation guide.

### Changed
- `parse`, `check`, `object`, `compile` and `run` use the Rust-native compiler path.
- Hertz compilation no longer invokes Python, CPython, C source generation, GCC or Clang.
- Executable source must define `main() -> int` with no parameters.

### Limitations
- This is an experimental compiler prototype, not a complete Python implementation or general-purpose Hertz runtime.
- Native execution is restricted to the documented `int`/`bool` subset.
- Strings, collections, classes, imports, I/O, exceptions, async, standard library, package manager and Python package compatibility are not included.
- Linux compilation requires GNU `ld` and glibc development startup objects. Windows compilation requires MSVC `link.exe` and the Windows SDK.
- The parser is an upstream Rust parser adapter, not yet a Hertz-owned parser.

### Release status
- Published as [GitHub Release v0.0.3](https://github.com/hertz-language/hertz/releases/tag/v0.0.3) on 2026-12-27.
- Includes Linux x86_64 and Windows x86_64 archives, each with a SHA-256 sidecar.
