# Hertz compiler architecture

## Current pipeline

Source text -> Hertz-owned Rust lexer -> Hertz-owned AST parser for the selected Python-style syntax profile -> strict semantic/type checking -> ownership analysis -> typed semantic IR -> verified MIR -> Cranelift object generation -> platform linker.

The parser, semantic frontend and compiler are implemented in Rust. Hertz does not invoke Python, embed CPython or generate C as a fallback.

## v0.0.5 implementation state

The public parser uses the Hertz-owned lexer, AST and parser. Semantic source lowering consumes the Hertz-owned AST; Ruff parser and AST dependencies have been removed. The grammar is intentionally a selected profile, not complete Python 3.14 grammar.

The current semantic frontend requires explicit function parameter and return annotations. It infers supported local scalar expressions, fixes the inferred local type and rejects incompatible reassignment. Any is an explicit dynamic escape hatch, never inferred; it propagates through the supported semantic expression subset while ownership checks still apply. object is a safe top type, not Any. The native backend rejects Any and object until their runtime representations and ABI are implemented.

The compiler lowers the supported typed semantic IR into verified MIR. Cranelift emits native object code for int/bool and IEEE-754 binary64 float values, local slots, direct calls, supported arithmetic/comparisons, branches, loops and returns. Float parameters and returns use the platform Cranelift F64 ABI.

Linux x86_64 glibc linking uses GNU ld with glibc startup objects. The CLI also has a static musl build for musl-based distributions, but generated native linking on a musl host is not yet supported. Windows x86_64 linking uses MSVC link.exe and the Windows SDK. Local Linux release verification and cross-target checks for musl, Windows MSVC and Windows GNU pass; hosted Linux/musl/Windows release CI remains a release gate.

## CLI and distribution

The CLI executable is hz. The v0.0.5 development branch adds stable-release self-update, explicit version selection, SHA-256 verification, binary smoke testing, Linux atomic replacement/rollback and a Windows post-exit replacement helper.

Bootstrap installers are provided for Linux x86_64 on glibc- and musl-based distributions and Windows x86_64. Native deb/rpm/AppImage/MSI packages, additional CPU architectures, release signing, integrated uninstall and native linking on musl hosts remain future work.

## Explicit limitations

This is not a complete Python implementation or general-purpose Hertz runtime. The current language profile does not yet provide a complete class/object model, imports/module resolution, exceptions, pattern matching, generators, async execution, generics, protocols, dynamic Any/object runtime, full borrow checking, standard library or package registry.

Parser acceptance, static type checking, MIR lowering, native execution and runtime behavior are separate capabilities. Unsupported syntax or semantics must produce diagnostics and must never be silently dropped.

## Backend decision

Cranelift is the current native backend. It remains behind the backend interface and must not be treated as part of the normative language specification. Backend-specific ABI and platform details belong in this architecture document and the compatibility matrix.

## Release honesty

A release may claim only the syntax, semantic and runtime capabilities that are represented in the compatibility matrix and verified by tests on the claimed platforms. Linux and Windows builds, tests, native link/run smoke tests, installer validation, packaged artifacts and updater verification are required before publishing v0.0.5.
