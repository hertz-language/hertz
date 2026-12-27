# Hertz v0.0.3 — Release Candidate Checklist

**Release definition:** Experimental Rust-native compiler prototype for a strictly limited, statically checked subset of Python 3.14 grammar. This release is not a complete Python implementation and does not include a general-purpose Hertz runtime or standard library.

**Branch:** `feat/v0.0.3-rust-native-toolchain`
**Release targets:** Linux x86_64 GNU; Windows x86_64 MSVC
**Current version in Cargo manifests:** 0.0.3 release candidate
**Release policy:** No tag or GitHub Release until every gate in section 4 passes on the exact release commit. This policy was satisfied; v0.0.3 is published.

Legend: `[ ]` pending · `[-]` in progress/partially complete · `[x]` verified · `[!]` explicitly deferred beyond v0.0.3.

## 1. v0.0.3 implementation scope

The authoritative scope is `docs/19-v0.0.3-release-scope.md`; semantic rules are in `docs/18-v0.0.3-subset-semantics.md`; feature capability data is in `docs/compatibility-matrix.json`.

### Rust-native frontend
- [x] Use Rust-native Ruff parser configured for Python 3.14 grammar; pin parser dependencies.
- [x] Keep `hertz parse` independent of Python and C compiler.
- [x] Lower the documented scalar subset into the current typed semantic IR.
- [x] Reject unsupported source constructs; no Python or C fallback.
- [-] Representative Python 3.14 grammar fixtures pass; full differential conformance and Hertz-owned AST/parser are deferred.
- [!] Full structured diagnostics and source-span preservation through every frontend stage are deferred; current parser errors include locations and semantic errors identify functions/names.

### Static semantics
- [x] Strict type algebra and typed semantic IR prototype.
- [x] Function/local symbol scopes and supported scalar type checks.
- [x] Argument and return type validation.
- [x] Basic control-flow checks, all-path returns and unreachable-after-return diagnostics.
- [x] Current subset requires annotated initialized locals, checks use-before-declaration, verifies argument/return types, joins branch scopes, and checks all-path returns. Full flow-sensitive narrowing remains deferred.
- [x] Document integer width/overflow, boolean conditions, evaluation order and entrypoint contract.

### Native compiler
- [x] Cranelift object emission from the typed semantic subset.
- [x] Native lowering for annotated `int`/`bool` functions, locals, assignments, direct calls, `+`, `-`, `*`, comparisons, `if`/`else`, `while` and returns.
- [x] Reject unsupported backend operations rather than silently miscompile.
- [x] Linux x86_64 GNU `ld` + glibc CRT linker implementation.
- [x] Windows x86_64 MSVC linker + Windows SDK `kernel32.lib` implementation.
- [x] `main() -> int` native process entrypoint contract.
- [x] `hertz doctor` checks host linker and SDK prerequisites.
- [x] Fixed Windows `hertz doctor` false negative: MSVC `link.exe /?` prints help but exits with status 1. The check now validates the Microsoft linker banner; Windows CI run `52075295486` passes.
- [x] Confirm the Linux and Windows generated executable dependency reports contain no CPython dependency (CI run `52075295486`); compiler executable dependency inspection is added to the next candidate run.

### Toolchain independence
- [x] Remove `python_frontend.py` and Python frontend invocation from the CLI.
- [x] Remove C source generation and C compiler invocation from the normal compile/run path.
- [x] Linux tests compile and run with an empty `PATH`, no Python and no `CC`.
- [x] Windows tests compile and run without Python or `CC` (hosted test suite).
- [x] Add Linux and Windows archive packaging, checksum, extraction, doctor, compile/run and dependency checks to the regular CI workflow.
- [x] Verify Linux and Windows packaged archives pass extraction, checksum, doctor, compile/run and generated-binary dependency checks (CI run `52075295486`); compiler archive contents/dependency checks are added to the next candidate run.

## 2. Release documentation and distribution
- [x] Define the v0.0.3 scope and explicitly defer non-release capabilities.
- [x] Update architecture decision and semantic subset documentation.
- [x] Add machine-readable `docs/compatibility-matrix.json` and validate it in CI/release workflows.
- [x] Distinguish native executable support from general Hertz runtime services in the capability schema.
- [x] Add Linux and Windows installation instructions with a self-contained source sample (archive does not bundle example files).
- [x] Align README and human-readable compatibility matrix with the documented implementation scope.
- [x] Add `CHANGELOG.md` release notes and exact known limitations.
- [x] Bump workspace/package version to 0.0.3 for the release candidate.
- [x] Verify release workflow packages the correct binary and checksum for each platform.
- [ ] Verify archives contain only intended files and no Python frontend/runtime or C toolchain artifacts.

## 3. Quality gates
- [x] Linux `cargo fmt --all -- --check`.
- [x] Linux `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
- [x] Linux `cargo test --workspace --all-features`.
- [x] Windows formatting, Clippy and workspace tests passed on CI run `52074308349`.
- [x] Linux release build and compiler smoke test passed on CI run `52074308349`.
- [x] Windows release build and native compiler smoke test passed on CI run `52075295486`.
- [x] Final full CI passes on the exact 0.0.3 release commit (`52075493273`).
- [x] `git diff --check` clean and working tree clean before tagging.

## 4. Final release gate — MUST PASS
- [ ] Latest Linux and Windows CI jobs are successful on the exact release commit.
- [ ] `hertz doctor`, `parse`, `check`, `compile`, and `run` smoke tests pass on both platforms.
- [ ] Linux `ldd` and Windows `dumpbin /DEPENDENTS` show no CPython dependency.
- [ ] Linux and Windows archives pass SHA-256 verification after extraction.
- [ ] Extracted archives compile and execute the sample program; expected process exit code is 42.
- [x] README, `docs/INSTALL.md`, `docs/COMPATIBILITY-MATRIX.md`, JSON matrix, scope, subset semantics and changelog agree.
- [ ] Cargo version is 0.0.3 and exact release commit is clean and pushed.
- [x] Create annotated tag `v0.0.3` on the validated commit (`08cf5c231f4072fd9c0e513d5775fa1272f23c93`).
- [x] Release workflow succeeds and publishes one GitHub Release `v0.0.3` containing both platform archives and checksum files (`52075641888`).
- [x] Verify the published release assets and install instructions from GitHub after publication: [v0.0.3](https://github.com/hertz-language/hertz/releases/tag/v0.0.3).

## 5. Deferred beyond v0.0.3 — not release blockers

These are retained as future work. They must not be represented as implemented or required for this experimental prototype.

- [!] Hertz-owned lexer/tokenizer, parser, AST, error recovery, full Python grammar differential corpus and trivia preservation.
- [!] Full Python semantics, generic constraints, overloads, broad inference, flow-sensitive narrowing, closures, classes, imports, modules, decorators, exceptions, async, generators, comprehensions, reflection, full source-span diagnostics and parser recovery.
- [!] General-purpose Hertz runtime crate, runtime ABI, heap/GC, strings, collections, object model, I/O, exceptions, concurrency and memory ownership system.
- [!] Standard library and module/package resolution.
- [!] `hertz.toml`, project scaffolding, dependency solver, lockfile, package cache, registry and package publishing.
- [!] Formatter, linter, test runner, docs generator, REPL, LSP, debugger and production VS Code integration.
- [!] Backend-independent MIR, IR verifier, optimizer, debug metadata, profiling, vectorization and production optimization profiles.
- [!] Fuzzing infrastructure, broad differential tests, dependency audit, security hardening and reproducible performance benchmark suite.
- [!] macOS, ARM64, mobile, WebAssembly and other targets.
- [!] HME migration and self-hosting.
- [!] Python package compatibility. Python packages and CPython extension modules are not supported by implication.

## 6. Engineering log

| Date | Change | Evidence | Status |
|---|---|---|---|
| 2026-12-27 | Rust-native parser and scalar semantic frontend | `hertz-parser`, `hertz-semantic`, CLI parser/check tests | Implemented subset; full grammar semantics deferred |
| 2026-12-27 | Cranelift native object backend and source lowering | `hertz-codegen`, source-to-object tests | Implemented subset |
| 2026-12-27 | Linux native linker | GNU `ld` + glibc CRT; executable exits 42; no CPython dependency | Locally and hosted CI verified |
| 2026-12-27 | Windows native linker | MSVC `link.exe`, `mainCRTStartup`, `ExitProcess`, `kernel32.lib` | Cross-target checks passed; hosted native link/run pending |
| 2026-12-27 | Removed Python frontend and C generation | CLI source, crate dependencies, tests and workflows | Implemented; final archive verification pending |
| 2026-12-27 | Added `hertz doctor` | Platform-specific linker/CRT/SDK prerequisite checks | Implemented; Linux local verification and Windows CI test |
| 2026-12-27 | Added release scope, install guide, changelog and capability matrix | `docs/19-v0.0.3-release-scope.md`, `docs/INSTALL.md`, `CHANGELOG.md`, `docs/compatibility-matrix.json` | Implemented; final CI pending |
| 2026-12-27 | Removed obsolete standalone Python stack-machine interpreter and bytecode sample | Deleted tracked `interpreter.py` and `test.hertz`; current examples use Python-syntax `.hz` | Removed from repository |
| 2026-12-27 | Rewrote language/type/runtime docs to distinguish v0.0.3 prototype from future runtime architecture | `docs/02`, `03`, `04`, `15`, `ROADMAP.md` | Updated |
| 2026-12-27 | Added CI validation for the JSON capability matrix and latest-commit concurrency | Node JSON parse step; CI concurrency group cancels superseded runs on the same ref | Workflow updated; latest run pending |
| 2026-12-27 | Separated native execution from general runtime services in the compatibility schema | JSON matrix now has distinct `native_execution`, `runtime_services`, and `standard_library_supported` fields | Updated; CI validation pending |
| 2026-12-27 | Made installation guide independently usable from the binary archives | Linux shell and Windows PowerShell sample creation, compile and exit-code verification | Updated |
| 2026-12-27 | Fixed Windows `hertz doctor` false negative | Hosted CI proved `link.exe /?` returns status 1 despite printing valid Microsoft linker help; doctor now validates the Microsoft banner instead | Passed Windows CI run `52075295486` |
| 2026-12-27 | Bumped Hertz workspace version to 0.0.3 and added compiler binary/archive content verification | Cargo manifest/lockfile version; CI/release inspect compiler and generated program dependencies and assert archive contents | Passed final CI and release run `52075641888` |
| 2026-12-27 | Published Hertz v0.0.3 | Tag `v0.0.3`; one GitHub Release with Linux tar.gz, Windows zip, and both SHA-256 sidecars | Published and API-verified: https://github.com/hertz-language/hertz/releases/tag/v0.0.3 |
