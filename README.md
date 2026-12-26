# Hertz

Hertz is an experimental statically typed, ahead-of-time compiled language project with a Python-oriented source frontend and an independent native runtime.

> **Status: experimental specification/prototype 0.0.1.** This repository does not yet contain a production compiler, complete type checker, native code generator, or production runtime. The existing stack-machine interpreter is historical research.

## Product direction

- Native Hertz source uses the proposed .hz extension and enforced static typing.
- A Python frontend targets a documented, statically analyzable subset of .py.
- Both frontends lower to shared typed IR where semantics align.
- Native Hertz executables must not embed, link, bundle, invoke, or fall back to CPython.
- The runtime and standard library are independently implemented.
- Python packages require explicit migration assessment. CPython-dependent packages and binary extensions are not assumed to work unchanged.
- CPython-independent native libraries may be reused through the Hertz Native Extension ABI.
- The Hertz Migration Engine (HME) inventories dependencies and unsupported constructs.

## Architecture

Source frontend -> AST/HIR -> name resolution and static type checking -> typed IR -> optimization -> native backend -> independent runtime and standard library. LLVM is the initial backend candidate, not an implemented or final commitment. The IR remains backend-neutral.

The .py frontend is not a promise to compile arbitrary Python. Dynamic execution, reflection, monkey-patching, CPython object semantics and unsupported constructs must be diagnosed or explicitly migrated. There is no CPython runtime fallback.

## Current implementation

The Rust workspace added in 0.0.1 is a scaffold and status CLI only. It does not parse or compile Hertz programs. See ROADMAP.md and docs/.

## Development

Requires stable Rust and Cargo. Run cargo fmt --all -- --check, cargo clippy --workspace --all-targets --all-features -- -D warnings, and cargo test --workspace.

## License

No license is asserted by this release. A license decision and legal review are required before accepting external contributions or distributing binaries.
