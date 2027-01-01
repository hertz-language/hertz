# 15 — Historical v0.0.2 bootstrap implementation

This document records the historical implementation that shipped in v0.0.2. It is not the v0.0.3 architecture or installation contract.

## Bootstrap toolchain

- Rust CLI for command-line orchestration.
- Python 3.14 AST frontend in `python_frontend.py`.
- C11 source generation as a temporary native backend.
- System C compiler to produce native executables.

The bootstrap executable path required Python 3.14 and a C compiler. It generated native executables that did not embed or link CPython, but the compiler itself still depended on the Python frontend and C compiler.

## v0.0.3 replacement

The v0.0.3 development branch removes the Python frontend and C generation from the compiler path. It uses the Rust-native parser adapter, restricted typed semantic frontend, Cranelift object backend, and platform linkers. See `17-v0.0.3-rust-native-architecture.md` and `19-v0.0.3-release-scope.md` for the current implementation contract.
