# Hertz Current Implementation Audit

**Audit date:** 2026-12-27
**Working branch:** work/v0.0.4-hz-cli
**Upstream baseline:** feat/v0.0.4-foundations at 2ed4a62
**Release target:** 0.0.4 (experimental compiler foundations)

## Repository baseline

The compiler workspace has been reconciled onto the v0.0.4 foundations implementation. Earlier local CLI/diagnostic work was preserved in the working branch and the previous main-branch work was retained in a Git stash.

The v0.0.4 workspace contains the Rust-native CLI, parser adapter, type system, semantic frontend, MIR, code generator, linker, diagnostics and runtime prototype crates. The CLI package/binary is `hz-cli` / `hz`; the language and library crates retain Hertz branding.

## Implemented compiler pipeline

| Stage | Current implementation | Limitations |
|---|---|---|
| Source parsing | Rust-native Ruff Python parser adapter targeting Python 3.14 | Not a Hertz-owned parser; representative fixtures do not prove full differential grammar conformance |
| Diagnostics | Shared diagnostics with stable codes, source excerpts, tab/Unicode-aware columns, JSON output, parser locations, statement-level unsupported-syntax spans and function-level typed-check spans | Parser recovery, expression-level typed spans and end-to-end MIR/backend source maps remain incomplete |
| Semantic analysis | Typed scalar semantic IR, supported-subset static checks and conservative move analysis prototype | Restricted types, expressions, functions and control flow; move analysis is not a complete borrow checker |
| MIR | Typed semantic-IR-to-MIR lowerer for the represented subset, including float payloads; verifier enforces function-wide SSA identity, block-local use, type/signature rules and entry reachability | Native backend remains int/bool-only; expression-level source spans, runtime-aware MIR and fuzz/property tests are deferred |
| Native code generation | Cranelift consumes MIR only after mandatory verification; supports documented int/bool operations, local slots, calls and structured control flow | Restricted operations/types; unsupported operations are rejected explicitly |
| Linking | Linux GNU ld/glibc and Windows MSVC/Windows SDK paths | macOS and other targets are not implemented |
| Runtime | Minimal native process entrypoint plus an isolated Rust value/runtime prototype | Runtime prototype is not integrated with generated code; no general runtime ABI, ownership/drop glue or standard library |
| Package management | No Spectrum client or dependency resolver | Registry, manifest, lockfile, install and publish are later work |

## CLI contract

Implemented commands:

- help / --help / -h
- version / --version / -V
- status
- doctor
- parse
- check
- object
- link
- compile
- run

The CLI recognizes planned Spectrum commands and planned developer commands. These return exit code 3 and do not execute package/compiler operations. Unknown commands return exit code 2.

## Verification evidence

Local verification on the release candidate must include:

- Rust formatting check.
- Workspace Clippy with warnings denied.
- All workspace unit, integration and doc tests.
- Release build.
- Linux and Windows native compile/link/run smoke tests.
- Packaged archive extraction, checksums and dependency inspection.
- Clean-checkout build and hosted GitHub Actions completion.

The current local environment can validate Linux. Windows validation is delegated to the release workflow's Windows runner and must be observed before calling the release published.

## v0.0.4 release boundary and deferred work

1. Complete expression-level semantic source spans and source maps through MIR/backend diagnostics.
2. Expand native Cranelift support for verified float and runtime-backed types only after their semantics and ABI are specified.
3. Define the runtime ABI, value representation, ownership/borrowing and destruction model before general runtime work.
4. Implement module/import resolution and Spectrum package workflows in their later milestones.
5. Expand Python grammar differential testing; the current Ruff adapter and representative fixtures do not prove full Python 3.14 conformance.

The v0.0.4 compiler-foundation boundary intentionally does not require a Hertz-owned parser, full cross-block SSA/phi nodes, a general runtime, the standard library or Spectrum. MIR uses typed local slots for cross-block state and block-local SSA values; phi nodes and dominance analysis are therefore not part of this MIR contract.

## Important compatibility statement

The parser accepts broad Python 3.14 grammar, but type checking, MIR lowering and native execution support only a narrow documented subset. This is not full Python semantic compatibility. Python `int` is arbitrary precision; the current native `int` is signed 64-bit wrapping arithmetic. No CPython runtime fallback is permitted.
