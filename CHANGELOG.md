# Changelog

All notable Hertz changes are recorded here.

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
