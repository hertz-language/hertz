# Hertz v0.0.3 — Rust-Native Compiler and Developer Toolchain

**Release objective:** Make Hertz a Python-syntax programming language whose compiler, parser, type checker, runtime, build pipeline, and developer tools are implemented in Rust. Python is a syntax-compatibility reference only; it must not be required to build or use Hertz. The initial release target is Linux x86_64 and Windows x86_64, with macOS/ARM64 tracked as follow-on targets unless explicitly completed and tested.

**Release policy:** Do not publish v0.0.3 until every item marked `RELEASE BLOCKER` is complete, all acceptance gates pass on clean machines, release artifacts are verified, and the compatibility matrix is accurate. Do not claim full Python runtime compatibility merely because Python syntax parses.

**Status legend:** `[ ]` Not started · `[-]` In progress · `[x]` Verified complete · `[!]` Blocked/deferred with reason.

---

## 0. Existing implementation audit

- [x] Confirm current compiler CLI is Rust.
- [x] Confirm `python_frontend.py` currently owns parsing, static subset analysis, C generation, and compiler invocation.
- [x] Confirm current backend emits C and invokes a system C compiler.
- [x] Confirm current release packages the Python frontend and requires Python 3.14 plus a C compiler.
- [ ] Record current supported syntax/type/codegen subset in a machine-readable compatibility matrix.
- [ ] Capture baseline correctness, compile-time, runtime, binary-size, and memory benchmarks.
- [ ] Identify and classify every existing Python/C toolchain dependency in source, tests, CI, release, docs, and scripts.

## 1. Language contract and architecture — RELEASE BLOCKER

- [x] Specify the exact Python syntax version targeted by Hertz v0.0.3: Python 3.14 grammar.
- [ ] Separate syntax compatibility, static typing, runtime semantics, standard-library coverage, and backend lowering in all docs and reports.
- [ ] Specify Hertz-specific static typing rules; no implicit `Any`/dynamic escape hatch.
- [-] Specify executable-subset integer width/overflow, float/string representation, strict boolean conditions, scalar comparisons, evaluation order and entrypoint semantics in `docs/18-v0.0.3-subset-semantics.md`; exceptions, iteration, memory ownership and concurrency remain out of current scope.
- [ ] Define compiler pipeline and crate boundaries.
- [ ] Define source spans and structured diagnostic schema.
- [-] Define typed HIR and backend-independent MIR contracts: an initial typed semantic IR exists; a verified MIR contract remains pending.
- [ ] Define runtime ABI and native linking strategy for Linux and Windows.
- [-] Record parser/backend/runtime technology choices and alternatives in ADR 017; parser ownership and backend benchmark review remain pending.
- [ ] Evaluate the maintenance/API stability of the upstream Rust parser dependency; pin, vendor, fork, or replace it according to the documented long-term parser ownership decision.
- [ ] Define a feature capability matrix: parsed, type-checked, lowered, runtime-supported, standard-library-supported.

## 2. Rust-native frontend — RELEASE BLOCKER

### 2.1 Lexer/tokenizer
- [ ] Add `hertz-lexer` crate.
- [ ] Implement identifiers, keywords, numeric/string literals, operators, delimiters, comments.
- [ ] Implement indentation, `INDENT`/`DEDENT`, logical/physical newlines, continuation rules.
- [ ] Implement escapes, Unicode identifiers policy, and source offsets.
- [ ] Add lexer unit tests, invalid-input tests, and fuzz targets.

### 2.2 Parser and syntax tree
- [x] Add `hertz-parser` crate as an isolated Rust-native parser adapter; Hertz-owned AST is still pending.
- [-] Integrate Rust-native Python grammar parsing through the isolated `hertz-parser` crate; current fixtures pass with the parser configured for Python 3.14. Full grammar conformance and Hertz-owned AST remain pending.
- [ ] Implement statements: assignments, functions, classes, imports, control flow, exceptions, context managers, pattern matching, decorators, annotations, async syntax, and type parameters as specified for the target version.
- [ ] Preserve exact source spans and useful formatting/trivia where required.
- [ ] Implement parser recovery and structured syntax diagnostics.
- [-] Add representative valid/invalid Python 3.14 grammar fixtures covering type parameters/defaults, type aliases, template strings, f-strings, comprehensions, async, pattern matching, exception groups and control flow; full CPython grammar corpus differential coverage remains pending.
- [ ] Add AST inventory test: every AST node must be explicitly classified by semantic analysis and backend capability reporting.
- [x] Verify the `hertz parse` command uses the Rust parser and does not invoke Python, including an integration test with an empty `PATH`; verify the full toolchain is Python-free remains pending.

## 3. Semantic analysis and static type system — RELEASE BLOCKER

- [x] Add `hertz-semantic` and `hertz-types` crates with an initial type algebra and typed semantic IR checker.
- [-] Implement initial function and lexical local scopes in typed semantic IR; module/class/comprehension/closure scopes remain pending.
- [-] Implement initial local/function symbol resolution and declaration validation; full module/import/class resolution remains pending.
- [-] Implement initial primitive, collection, callable, nominal, union, optional, and error type algebra; literal/generic semantics and full conformance remain pending.
- [-] Implement initial annotated HIR type checking; AST-driven bidirectional checking and inference remain pending.
- [ ] Implement generic constraints and overload resolution where included in the contract.
- [ ] Implement flow-sensitive narrowing and control-flow joins.
- [-] Implement return type and basic branch/loop scope checks; complete definite assignment, reachability and all-path return analysis remain pending.
- [ ] Implement explicit dynamic/unsafe boundaries; reject unresolved types in strict mode.
- [ ] Ensure every AST node receives an explicit semantic result or diagnostic; never silently skip nodes.
- [-] Add initial positive/negative semantic HIR tests; AST-level type fixtures and broad regression coverage remain pending.

## 4. Intermediate representation and optimization — RELEASE BLOCKER

- [-] Add initial typed IR inside `hertz-semantic`; dedicated HIR/MIR crates and verified MIR remain pending.
- [ ] Lower validated AST into typed HIR.
- [ ] Lower HIR into backend-independent MIR/control-flow graph.
- [ ] Represent conversions, calls, memory operations, branches, loops, and returns explicitly.
- [ ] Add IR verifier and invariant tests.
- [ ] Implement constant folding and propagation.
- [ ] Implement dead-code elimination.
- [ ] Implement common-subexpression elimination where safe.
- [ ] Implement basic inlining only where semantics are preserved.
- [ ] Add optimization-level controls and differential correctness tests.

## 5. Native backend and linker — RELEASE BLOCKER

- [-] Add `hertz-codegen` crate with a Cranelift object emitter; backend abstraction and complete lowering remain pending.
- [x] Select Cranelift as the initial native backend candidate and document the provisional decision in ADR 017.
- [-] Generate native object code directly from typed semantic IR for integer/bool functions, locals, assignments, direct calls, comparisons, if/else and while; MIR integration and full language lowering remain pending.
- [-] Implement native lowering for the current documented subset: integer/bool functions, locals, assignments, direct calls, comparisons, if/else and while; full language feature lowering remains pending.
- [ ] Implement target ABI/calling conventions and runtime symbol resolution.
- [-] Implement native object-file generation for a restricted integer/bool subset on the host platform; platform linker integration for Linux x86_64 and Windows x86_64 remains pending.
- [ ] Support debug and release build profiles.
- [-] Add native object artifact validation tests; executable validation and execution tests remain pending.
- [-] Remove `CC`/GCC/Clang requirement from Linux native compile/run; Windows target linking and full CI toolchain independence remain pending.
- [x] Verify no C source is generated or compiled in the Rust-native Linux compile/run path; cross-platform parity remains pending.

## 6. Hertz runtime — RELEASE BLOCKER

- [ ] Add `hertz-runtime` crate with documented ABI.
- [ ] Implement runtime startup/shutdown and panic/error reporting.
- [ ] Implement value representation and primitive operations.
- [ ] Implement strings and the collections required by the supported subset.
- [ ] Define and implement memory allocation/reclamation strategy.
- [ ] Implement function calls, closures, and object behavior to the extent claimed by v0.0.3.
- [ ] Implement exceptions only if included in the executable feature set; otherwise diagnose explicitly.
- [ ] Add runtime conformance and memory-safety tests.
- [-] Verify Linux native output does not embed, link, invoke, or fall back to CPython; cross-platform executable verification remains pending.

## 7. Standard library and modules

- [ ] Define standard-library API and versioning policy.
- [ ] Implement core, strings, collections, math, I/O, paths, filesystem, JSON, time, and process modules for the v0.0.3 supported scope.
- [ ] Implement module/import resolution and deterministic module initialization.
- [ ] Add standard-library unit and integration tests.
- [ ] Document unsupported Python standard-library modules and native-extension limitations.

## 8. Package manager and project system

- [ ] Define `hertz.toml` manifest.
- [ ] Implement `hertz new` and `hertz init` project scaffolding.
- [ ] Implement dependency declarations and local path dependencies.
- [ ] Implement semantic-version resolution and deterministic lockfile.
- [ ] Implement package cache and integrity verification.
- [ ] Implement install/update/add/remove commands.
- [ ] Implement workspace support if included in v0.0.3 scope.
- [ ] Implement package registry publishing only after package security and reproducibility checks.

## 9. Developer tools

- [ ] Implement `hertz fmt` with stable formatting and idempotence tests.
- [ ] Implement `hertz lint` with documented rules and configurable diagnostics.
- [ ] Implement `hertz test` and test discovery/assertion support.
- [ ] Implement `hertz doc` for source/API documentation.
- [ ] Implement `hertz repl` only if runtime semantics are ready.
- [ ] Implement `hertz lsp` with diagnostics, completion, hover, definition, references, and rename for supported language constructs.
- [x] Implement `hertz doctor` to diagnose Linux linker/CRT/dynamic-loader and Windows MSVC linker/SDK prerequisites.
- [ ] Add VS Code extension integration and verify Python syntax highlighting is not confused with Python execution.

## 10. CLI and distribution — RELEASE BLOCKER

- [ ] Finalize CLI commands: `new`, `init`, `parse`, `check`, `build`, `run`, `test`, `fmt`, `lint`, `add`, `remove`, `install`, `update`, `doc`, `lsp`, `clean`, `doctor`, `version`.
- [-] Document and test `parse`, `check`, and experimental `object`; remaining CLI commands and exit-code contracts remain pending.
- [-] Build standalone Linux x86_64 compiler distribution; clean-machine install and linker prerequisite verification remain pending.
- [ ] Build standalone Windows x86_64 distribution.
- [ ] Include required Hertz runtime/stdlib/tooling assets or bundle them into the executable where appropriate.
- [x] Remove `python_frontend.py` from the development branch and remove Python frontend invocation from the CLI; verify all CI/release scripts and end-user workflows remain Python-free.
- [ ] Do not require users to install Rust or a C compiler.
- [ ] Add checksums and release provenance.
- [ ] Test installation and hello-world build on clean Ubuntu and Windows environments.
- [ ] Document any unavoidable platform SDK/runtime prerequisites precisely.

## 11. Quality, security, performance and compatibility — RELEASE BLOCKER

- [ ] Rust formatting, Clippy with warnings denied, and full workspace tests pass.
- [-] Add malformed-source regression tests; fuzzing targets and sustained fuzz runs remain pending.
- [ ] Add semantic/type-checker regression tests.
- [ ] Add native backend differential tests.
- [ ] Add runtime memory and boundary tests.
- [ ] Add dependency audit and secret scanning to CI.
- [ ] Run Linux and Windows CI for every release candidate.
- [ ] Run benchmarks for arithmetic, calls, recursion, sorting, strings, collections, allocation, I/O, startup, and compile time where supported.
- [ ] Compare against a clearly identified CPython version and document methodology.
- [ ] Report median and variance across repeated runs; do not publish one-run speedup claims.
- [ ] Publish compatibility matrix and known limitations.

## 12. Self-hosting — FUTURE / NOT A v0.0.3 RELEASE BLOCKER

- [ ] Define self-hosting milestones.
- [ ] Port selected compiler components to Hertz after the Rust compiler is stable.
- [ ] Build Hertz compiler with Hertz and verify reproducibility.

## 13. Final release gate — MUST PASS BEFORE v0.0.3

- [ ] All `RELEASE BLOCKER` tasks above are complete or explicitly removed from v0.0.3 scope through a documented decision.
- [ ] No Python source/frontend or Python runtime dependency remains in the compiler, CI, release archive, or end-user workflow.
- [ ] No C code generation or GCC/Clang dependency remains in the normal Hertz compilation path.
- [ ] All published syntax/type/runtime/backend claims match verified tests.
- [ ] Clean-machine installation tests pass on Linux x86_64 and Windows x86_64.
- [ ] Full CI passes on the exact release commit.
- [ ] README, installation guide, language spec, compatibility matrix, and changelog are updated.
- [ ] Tag `v0.0.3` is created only after release gate approval.
- [ ] GitHub Release `v0.0.3` contains verified platform archives and SHA-256 checksums.

---

## Release notes / engineering log

| Date | Change | Evidence | Status |
|---|---|---|---|
| 2026-12-27 | Audited current v0.0.2 branch and confirmed Python frontend + C compiler dependency | `main.rs`, `python_frontend.py`, CI/release workflows, README | Verified |
| 2026-12-27 | Created v0.0.3 implementation checklist | Root `task.md` | In progress |
| 2026-12-27 | Added isolated Rust-native parser adapter targeting Python 3.14 grammar and routed `hertz parse` through it | `crates/hertz-parser`, CLI integration, 9 parser/CLI tests, empty-PATH integration test | Verified for current fixtures; full conformance pending |
| 2026-12-27 | Validated workspace tests, Clippy with warnings denied, release build, and parser execution with an empty PATH | `cargo test --workspace --all-features`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo build --workspace --release` | Passed |
| 2026-12-27 | Added strict type algebra and initial typed semantic IR checker | `crates/hertz-types`, `crates/hertz-semantic`; positive and negative unit tests | Prototype verified; not yet connected to source AST |
| 2026-12-27 | Added Cranelift object-code backend prototype | `crates/hertz-codegen`; object emission test for typed integer function; unsupported division/modulo rejected rather than miscompiled | Prototype verified; no executable linking/runtime integration |
| 2026-12-27 | Added Rust AST-to-semantic-IR lowering for a strict scalar subset and routed `hertz check` through it | `hertz-semantic::lower_source`, CLI `check`, source-lowering tests | Verified for supported fixtures; not yet a complete language frontend |
| 2026-12-27 | Verified both `parse` and `check` without Python on PATH | Cross-platform CLI integration tests | Passed locally on Linux; Windows CI evidence pending |
| 2026-12-27 | Corrected integer true-division typing and added regression coverage | Semantic checker test; Cranelift rejects unsupported division/modulo lowering | Passed |
| 2026-12-27 | Added all-path return analysis and unreachable-after-return diagnostics | Semantic control-flow tests for complete and incomplete if/else returns | Passed for current IR subset |
| 2026-12-27 | Added representative Python 3.14 grammar fixture | `crates/hertz-parser/tests/fixtures/python314_syntax.py`; includes type parameter defaults, type aliases, template strings, f-strings, async, comprehensions, match and exception groups | Fixture passes; full grammar conformance remains pending |
| 2026-12-27 | Cross-checked Windows MSVC target compilation and linting | `cargo clippy --workspace --all-targets --all-features --target x86_64-pc-windows-msvc -- -D warnings` | Passed |
| 2026-12-27 | Implemented Windows native entrypoint wrapper and MSVC linker integration | Cranelift emits `mainCRTStartup` calling `main()` then `ExitProcess`; `hertz-linker` discovers `kernel32.lib` and invokes `link.exe`; Windows CI uses MSVC dev environment | Cross-target compile/lint passed; hosted Windows link/run test pending |
| 2026-12-27 | Enabled CI push validation on the v0.0.3 development branch | `.github/workflows/ci.yml` includes `feat/v0.0.3-rust-native-toolchain` | Hosted Linux/Windows run pending |
| 2026-12-27 | Specified current executable-subset semantics | `docs/18-v0.0.3-subset-semantics.md` defines integer wrapping, bool conditions, scalar comparisons, evaluation order and `main() -> int` entrypoint | Documented; broader runtime semantics remain pending |
| 2026-12-27 | Added `hertz doctor` linker prerequisite diagnostics | Linux test validates GNU ld, glibc CRT and dynamic loader; Windows test validates MSVC linker and kernel32 import library | Linux verified locally; Windows test included in hosted CI |
| 2026-12-27 | Added cross-platform executable dependency checks and packaged-archive installation smoke tests | Linux `ldd`, Windows `dumpbin /DEPENDENTS`, archive checksum verification, extract-and-run checks | Workflow updated; hosted runner result pending |
| 2026-12-27 | Expanded parser/check no-Python-path tests to Windows CI | CLI integration tests no longer Unix-gated | Local Linux pass; Windows runner pending |
| 2026-12-27 | Connected Rust parser, semantic checker and Cranelift object emitter through `hertz object` | End-to-end source-to-object test and CLI test with empty PATH and no `CC` | Passed locally on Linux; Windows CI pending |
| 2026-12-27 | Extended Cranelift lowering to locals, assignments, comparisons, if/else and while loops | Backend control-flow object tests and end-to-end source-to-object fixture | Passed locally on Linux; runtime execution and Windows CI pending |
| 2026-12-27 | Added Linux x86_64 PIE linker using GNU ld + glibc CRT and routed `hertz compile`/`run` through Rust-native codegen | `hertz-linker` integration test builds and executes a native PIE with exit code 42; CLI test runs with empty PATH, no Python and no `CC` | Passed locally on Linux; Windows linker remains a release blocker |
| 2026-12-27 | Removed Python frontend source and removed Python/C bootstrap from CLI and CI/release workflows | `python_frontend.py` and cached bytecode removed; workflows no longer install Python or invoke GCC for Hertz source compilation | Local Linux tests pass; Windows executable linker pending |
| 2026-12-27 | Documented provisional compiler architecture and capability matrix | `docs/17-v0.0.3-rust-native-architecture.md`, `docs/05-compiler-architecture.md`, `docs/COMPATIBILITY-MATRIX.md` | Updated |

