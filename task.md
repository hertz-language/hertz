# Hertz — Engineering Master Task List

**Purpose:** Single root-level execution checklist for the Hertz programming language. This file tracks completed work, current gaps and future implementation. Detailed design remains in the linked architecture documents under `docs/`.

**Current baseline:** v0.0.4 is released. v0.0.5 is under development as a strictly statically typed Hertz language with a selected Python-style syntax profile, a Hertz-owned Rust frontend, explicit Any semantics and CLI distribution tooling. Hertz is not a complete Python implementation, general-purpose runtime or standard library.

**Non-negotiable language constraint:** Hertz source uses Python-style syntax for a selected, versioned language profile; it does not target all Python syntax or Python runtime behavior. Do not introduce custom syntax such as `fn`, `let`, brace-delimited blocks or non-Python declarations. Track syntax-profile coverage, static semantics, native execution and standard-library support separately. No CPython or C-source fallback is permitted.

## Status and task rules

- [x] **Completed** — implementation or deliverable is supported by recorded release evidence.
- [ ] **Pending** — not implemented or not yet verified.
- [~] **In progress / partial** — some capability exists, but acceptance criteria are not met.
- [>] **Deferred** — intentionally postponed; remains in scope unless explicitly removed by a design decision.

Rules:
1. Do not mark a task complete because documentation exists; implementation and test evidence are required unless the task itself is documentation.
2. Do not count parser acceptance as type-checking, lowering, runtime execution or Python compatibility.
3. Do not duplicate the same requirement in multiple sections. Cross-cutting requirements live in the shared acceptance criteria.
4. Preserve completed work and its evidence when updating this file.
5. Every new feature must have an owner, dependency, milestone and acceptance evidence before it is scheduled.
6. The 50 standard-library module names in section 8 are mandatory inventory items. A module can be deferred by priority, but it must never disappear from the inventory.

---

## 1. Product and language direction

- [x] Define Hertz as a Python-syntax, native-compilation language project.
- [x] Establish Rust as the implementation language for the v0.0.3 compiler toolchain.
- [x] Establish the current prototype boundary: restricted static semantics and native execution, not full Python compatibility.
- [x] Establish `.hz` as the canonical Hertz source extension; current parser also accepts `.py`.
- [x] Document the no-CPython-fallback and no-C-source-generation direction.
- [ ] Publish a normative, versioned language specification covering grammar, lexical rules, syntax, semantics and compatibility guarantees.
- [x] Define a public feature-support vocabulary: parsed, type-checked, lowered, native-executable, runtime-supported and standard-library-supported in `docs/22-language-compatibility-and-evolution.md` and the machine-readable compatibility matrix.
- [x] Define Python 3.14 as a syntax reference baseline for selected constructs; the Hertz language profile is intentionally narrower than Python.
- [x] Publish known v0.0.3 intentional semantic deviations with identifiers, rationale and compatibility impact; future deviations must follow the same policy.
- [x] Define pre-1.0 language evolution, deprecation and breaking-change policy; long-term support duration remains undecided until a stable release.

## 2. v0.0.3 — completed release baseline

The following items are recorded as completed for the published v0.0.3 release. They describe the implemented subset only.

### Frontend and static semantics

- [x] Replace the external parser adapter with the Hertz-owned Rust lexer/parser/AST for the selected Python-style source profile.
- [x] Keep parsing independent of Python and a C compiler.
- [x] Lower the supported scalar subset into typed semantic IR.
- [x] Reject unsupported source constructs instead of silently falling back.
- [x] Implement function and local symbol scopes for the supported subset.
- [x] Implement supported scalar type checks and argument/return validation.
- [x] Implement basic control-flow checks, all-path return checks and unreachable-after-return diagnostics.
- [x] Require explicit function parameter/return annotations; local annotations are required unless the supported initializer has an unambiguous inferred type.
- [x] Document current integer width/overflow, boolean conditions, evaluation order and entrypoint semantics.

### Native compilation and linking

- [x] Emit native objects using Cranelift from the typed semantic subset.
- [x] Compile annotated `int`/`bool` functions, locals, assignments, direct same-module positional calls, addition, subtraction, multiplication, comparisons, `if/else`, `while` and returns.
- [x] Reject unsupported backend operations rather than silently miscompiling them.
- [x] Implement Linux x86_64 linking using GNU `ld` and glibc startup objects.
- [x] Implement Windows x86_64 linking using MSVC `link.exe`, Windows SDK and `kernel32.lib`.
- [x] Define `main() -> int` as the current native process entrypoint contract.
- [x] Add `hertz doctor` checks for platform linker and SDK prerequisites.
- [x] Fix the Windows linker detection false negative by validating the Microsoft linker banner rather than relying on its help-command exit status.
- [x] Verify generated Linux and Windows executables do not depend on CPython.

### Toolchain, release and quality

- [x] Remove the obsolete Python frontend and C-source generation from the normal compile/run path.
- [x] Verify Linux compile/run tests work without Python, C compiler or a populated `PATH`.
- [x] Verify Windows compile/run tests do not require Python or `CC`.
- [x] Add Linux and Windows packaging, checksum, extraction, doctor, compile/run and dependency checks to CI/release workflows.
- [x] Add release scope, installation guide, changelog and machine-readable compatibility matrix.
- [x] Align README, human-readable compatibility matrix and release documentation with the actual supported subset.
- [x] Add CI validation for the compatibility matrix.
- [x] Add Linux formatting, Clippy and workspace test gates.
- [x] Pass Windows formatting, Clippy and workspace test gates.
- [x] Pass Linux and Windows release build and native compiler smoke tests.
- [x] Pass the final full CI run on the release commit.
- [x] Publish annotated tag `v0.0.3`.
- [x] Publish GitHub Release `v0.0.3` with Linux and Windows archives and SHA-256 sidecars.
- [x] Verify published release assets and installation instructions.

**Release evidence:** Git tag `v0.0.3`; release workflow run `52075641888`; final CI run `52075493273`; Windows validation run `52075295486`; release page: https://github.com/hertz-language/hertz/releases/tag/v0.0.3.

**Current v0.0.3 limits:** signed 64-bit wrapping integers; strict booleans; no native float, string/bytes, collection, class/object, import/module, exception, generator, comprehension or async support; no general-purpose Hertz runtime or standard library. Consult `docs/18-v0.0.3-subset-semantics.md`, `docs/19-v0.0.3-release-scope.md` and `docs/compatibility-matrix.json` for the authoritative release contract.

---

## v0.0.4 development log — current branch work

- [x] Create isolated branch feat/v0.0.4-foundations from the published v0.0.3 development baseline.
- [x] Add parser diagnostic records with stable codes HRT1001 (syntax error) and HRT1002 (unsupported grammar version syntax).
- [x] Preserve UTF-8 byte ranges and expose one-based line/column and end-line/end-column positions.
- [x] Keep the existing formatted-string parser APIs for compatibility while adding structured diagnostic APIs.
- [x] Add parser tests for structured syntax diagnostics and Unicode source locations.
- [x] Run workspace tests: 34 tests pass (10 CLI E2E, 7 codegen, 2 linker, 7 parser, 6 semantic, 2 type-system).
- [x] Run workspace Clippy with warnings denied, formatting check and git diff --check successfully.
- [x] Add a shared diagnostic crate with stable codes, severity, source spans, labels, notes and suggestions.
- [x] Preserve parser source spans and stable syntax diagnostic codes across the semantic-lowering boundary.
- [x] Emit structured, source-labelled diagnostics from CLI parse/check commands while preserving the legacy “syntax error” phrase.
- [x] Add the initial backend-independent MIR data model and structural verifier for blocks, SSA values, branches, calls and returns.
- [x] Add MIR positive/negative verifier tests and semantic diagnostic boundary regression test.
- [x] Add CI validation for the exact 50-module standard-library inventory and compatibility-matrix JSON.
- [x] Publish the feature-support vocabulary and distinguish grammar, static semantics, runtime semantics and library/package compatibility.
- [x] Pin Python 3.14 as the reference baseline for the selected Hertz syntax profile and document how the profile evolves.
- [x] Record known v0.0.3 semantic deviations with compatibility identifiers in the machine-readable matrix.
- [x] Publish language evolution, deprecation and RFC change-control policies for pre-1.0 development.
- [x] Add contributor workflow, code of conduct, security reporting policy and RFC template/process.
- [x] Update CI to run inventory validation on Linux and Windows and trigger on the v0.0.4 foundations branch.
- [ ] Extend syntax diagnostics with multi-error parser recovery, source labels on every semantic diagnostic, precise semantic spans, notes and suggestions.
- [ ] Lower the existing typed semantic IR into MIR and require MIR verification before native code generation.

## 3. Frontend, grammar and diagnostics

- [x] Build a Hertz-owned lexer/token model using Python-style syntax for the selected profile.
- [x] Build and connect the Hertz-owned Rust lexer, parser and AST for the selected Python-style syntax profile.
- [~] Preserve function-level source spans through AST and semantic analysis; statement/expression spans and source maps through MIR/codegen remain pending.
- [~] Build a versioned valid/invalid fixture corpus for the selected Hertz syntax profile; broaden coverage and publish a coverage report.
- [ ] Expand conformance coverage for the selected Hertz syntax profile and publish a coverage report.
- [x] Add parser-level structured diagnostics with stable codes, UTF-8 byte ranges and one-based line/column positions.
- [x] Introduce a shared diagnostic representation with severity, optional source span, labels, notes and suggestions.
- [~] Emit parser diagnostics with full source mapping and semantic diagnostics with stable codes; precise semantic expression spans, parser recovery, and contextual notes/suggestions remain pending.
- [ ] Add parser error recovery so one malformed construct does not unnecessarily suppress later diagnostics.
- [x] Expose structured parser diagnostics through the parser crate while retaining the formatted-string compatibility API.
- [x] Format parser and semantic diagnostics consistently in CLI parse/check output.
- [ ] Implement robust parser error recovery and diagnostic deduplication.
- [ ] Preserve comments/trivia where needed by formatter, refactoring and source tooling.
- [ ] Add parser fuzzing and regression fixtures for every fixed parser defect.

## 4. Type system and semantic analysis

- [x] Implement the initial strict type algebra and typed semantic IR for the v0.0.3 subset.
- [x] Implement initial function/local scopes and scalar argument/return validation.
- [~] Implement scalar local inference for supported expressions; scope-aware inference, generics and control-flow joins remain incomplete.
- [ ] Specify and implement generics, type parameters, constraints and variance.
- [ ] Specify structural typing/protocols and nominal typing interactions.
- [ ] Implement union, optional, literal and callable types as specified.
- [ ] Implement overload resolution and diagnostics for ambiguous calls.
- [ ] Implement flow-sensitive analysis, narrowing and definite-assignment rules.
- [ ] Specify `None` and optional-value safety.
- [ ] Specify and implement exhaustiveness checks where applicable.
- [ ] Add semantic conformance tests for soundness boundaries and regression cases.

## 5. IR, compiler and optimization

- [x] Implement the current typed semantic IR and Cranelift object backend for the v0.0.3 subset.
- [x] Add an initial backend-independent MIR crate with explicit basic blocks, SSA-like value IDs, instructions and terminators.
- [x] Add a structural MIR verifier for block identity/targets, SSA definitions, call targets, branch conditions and return contracts.
- [ ] Lower typed semantic IR into MIR and make verification a mandatory gate before backend lowering.
- [ ] Design a backend-independent verified MIR with explicit invariants.
- [ ] Define and test lowering contracts between AST, typed IR, MIR and backend IR.
- [ ] Add an IR verifier and negative tests for invalid IR states.
- [ ] Implement optimization passes only with correctness tests and documented pass ordering.
- [ ] Add debug metadata and source-level mapping for native debugging.
- [ ] Add deterministic/incremental compilation and dependency-aware cache invalidation.
- [ ] Add build graph scheduling and parallel compilation when the build model is defined.
- [ ] Establish reproducible compiler benchmarks before making performance claims.

## 6. Runtime and execution model

- [ ] Specify the runtime ABI, calling convention, value representation and versioning policy.
- [ ] Choose and document the memory model: ownership, reference counting, tracing GC or a justified hybrid.
- [ ] Define allocation, object lifetime, deallocation and cycle handling.
- [ ] Implement runtime support for strings, bytes, numeric types, collections and objects as the language features are enabled.
- [ ] Implement a consistent exception model, stack traces, exception chaining and cleanup behavior.
- [ ] Define resource management and deterministic cleanup semantics.
- [ ] Define thread-safety, data-race, synchronization and atomicity guarantees.
- [ ] Define async task scheduling, cancellation, event-loop ownership and shutdown behavior.
- [ ] Define process startup, arguments, environment, exit codes and runtime initialization.
- [ ] Add runtime diagnostics for memory use, allocation failures, deadlocks and resource leaks.
- [ ] Verify generated programs remain independent of CPython; document any required host system libraries.

## 7. Modules, imports, packages and build system

- [ ] Implement Python-compatible import syntax and a deterministic module-resolution algorithm.
- [ ] Specify package layout, package initialization, relative imports, namespace packages and circular imports.
- [ ] Define precedence for standard-library, project-local, installed and native-extension modules.
- [ ] Define a versioned project manifest and configuration schema.
- [ ] Implement dependency resolution, version constraints and deterministic lockfiles.
- [ ] Implement package installation, removal, update, caching and offline operation.
- [ ] Build a package registry with namespace ownership and package metadata.
- [ ] Implement package publishing, immutable versions, yanking/deprecation and provenance metadata.
- [ ] Add package checksum/signature verification and publisher identity.
- [ ] Define native extension packaging, loading and ABI compatibility.
- [ ] Define build targets, target triples, profiles and configuration.
- [ ] Support executable, static-library and dynamic-library outputs where the ABI supports them.
- [ ] Define native linking, symbol visibility and platform linker contracts.
- [ ] Define FFI and C ABI interoperability with explicit type, ownership and safety rules; this is interoperability, not a C-source fallback.
- [ ] Add cross-compilation and target SDK validation after host targets stabilize.

## 8. Standard library — mandatory 50-module inventory

**Inventory rule:** Exactly these 50 names are required. Every item remains tracked. Networking is lower priority and may be deferred in implementation sequencing, but must not be removed or forgotten. Each module is complete only when its API, implementation, docs, tests and supported-platform evidence pass the shared acceptance criteria in section 13.

### Core builtins — 5

- [ ] `builtins` — Built-in functions, constants, core operations and documented Python behavior.
- [ ] `types` — Runtime type objects, type inspection and supported type metadata.
- [ ] `typing` — Type annotations and runtime typing helpers; distinguish static-only constructs from runtime values.
- [ ] `enum` — Enum types, member identity, iteration, lookup and serialization behavior.
- [ ] `dataclasses` — Dataclass transformation, generated methods, fields, defaults and supported options.

### Data structures — 5

- [ ] `collections` — Collection types/utilities, ordering, equality, mutation and complexity contracts.
- [ ] `array` — Typed compact arrays, element type codes, indexing, mutation and buffer behavior.
- [ ] `heapq` — Heap operations, ordering, edge cases and complexity.
- [ ] `bisect` — Binary search and sorted-sequence insertion, bounds and comparison behavior.
- [ ] `queue` — FIFO, LIFO and priority queues, blocking and synchronization behavior.

### Text processing — 4

- [ ] `string` — String constants, formatting helpers, templates and text behavior.
- [ ] `re` — Regular-expression compile, match, search, substitution, split, flags and supported syntax.
- [ ] `textwrap` — Wrapping, filling, indentation, dedentation and whitespace handling.
- [ ] `unicodedata` — Unicode metadata, normalization, categories, combining classes and database version.

### Mathematics — 6

- [ ] `math` — Real-number functions, constants, domain errors and precision behavior.
- [ ] `cmath` — Complex-number functions, branch behavior, constants and errors.
- [ ] `decimal` — Decimal arithmetic, contexts, precision, rounding, signals and traps.
- [ ] `fractions` — Rational numbers, normalization, arithmetic and conversions.
- [ ] `statistics` — Descriptive statistics, numeric inputs, empty-data behavior and numerical stability.
- [ ] `random` — Pseudorandom generators, seeding, state, distributions and reproducibility.

### File system — 7

- [ ] `os` — OS interfaces, environment, process identifiers, permissions and platform behavior.
- [ ] `sys` — Runtime configuration, arguments, streams, paths, platform metadata and exit behavior.
- [ ] `pathlib` — Path objects, composition, normalization, metadata and traversal.
- [ ] `io` — Text/binary streams, buffering, in-memory streams, encoding and lifecycle.
- [ ] `shutil` — File/directory copy, move, deletion and metadata operations.
- [ ] `glob` — Wildcard expansion, recursive matching, ordering and hidden-file behavior.
- [ ] `tempfile` — Secure temporary files/directories, cleanup, permissions and lifecycle.

### Serialization — 4

- [ ] `json` — JSON encoding/decoding, value mappings, conversion hooks and parse errors.
- [ ] `csv` — Readers/writers, dialects, quoting, delimiters, newline and encoding.
- [ ] `tomllib` — TOML parsing, specification version, data mapping and diagnostics; explicitly document read-only scope if writing is not provided.
- [ ] `pickle` — Object serialization protocol, compatibility and security policy; document untrusted data as unsafe.

### Date and time — 4

- [ ] `time` — Clocks, timestamps, sleep, monotonic/performance clocks and resolution.
- [ ] `datetime` — Date/time types, timedeltas, parsing/formatting, arithmetic and timezone-aware behavior.
- [ ] `calendar` — Calendar calculations, month/weekday helpers, iterators and formatting.
- [ ] `zoneinfo` — IANA time-zone loading, lookup, daylight-saving transitions and missing-zone errors.

### Networking — 5 — lower implementation priority; retain all five

- [ ] `socket` — Socket creation, address resolution, TCP/UDP, timeouts, shutdown and platform errors.
- [ ] `ssl` — TLS contexts, certificate validation, secure defaults, hostname verification and protocol policy.
- [ ] `http` — HTTP status codes, methods, headers and request/response abstractions.
- [ ] `urllib` — URL parsing, quoting, query handling and supported request/client helpers.
- [ ] `email` — Message construction/parsing, headers, MIME parts, encodings and address parsing.

### Concurrency — 4

- [ ] `threading` — Threads, locks, events, conditions, semaphores and shutdown behavior.
- [ ] `multiprocessing` — Process creation, IPC, synchronization, pools and start methods.
- [ ] `concurrent` — Executors, futures, submission, result propagation, cancellation and shutdown.
- [ ] `asyncio` — Event loops, coroutines, tasks, futures, synchronization, streams and cancellation.

### Development — 6

- [ ] `logging` — Loggers, levels, handlers, formatters, filters, propagation and thread-safety.
- [ ] `unittest` — Test cases, assertions, fixtures, discovery, suites, runners and reporting.
- [ ] `traceback` — Exception traceback capture, formatting, chaining and source locations.
- [ ] `inspect` — Supported introspection of callables, signatures, frames, source metadata and members.
- [ ] `argparse` — CLI parsing, options, positional arguments, validation, help and errors.
- [ ] `subprocess` — Process spawning, arguments, pipes, environment, timeouts, exit status and safe invocation.

**Inventory audit:** Core 5 + Data structures 5 + Text 4 + Mathematics 6 + File system 7 + Serialization 4 + Date/time 4 + Networking 5 + Concurrency 4 + Development 6 = **50 modules**.

## 9. First-party developer tools

- [ ] Build a formatter with stable rules, configuration and idempotence tests.
- [ ] Build a linter with rule identifiers, severity configuration and suppression policy.
- [ ] Build a language server supporting diagnostics, completion, hover, definitions/references, rename and semantic highlighting.
- [ ] Build a debugger supporting breakpoints, stepping, stack frames, variable inspection and source mapping.
- [ ] Build a test runner with discovery, fixtures, assertions, filtering and machine-readable reports.
- [ ] Build a documentation generator for language, modules and project APIs.
- [ ] Build a REPL after runtime semantics support reliable interactive evaluation.
- [ ] Maintain VS Code integration against the stable language-server/compiler interfaces.
- [ ] Provide stable CLI exit codes, machine-readable output and non-interactive operation.
- [ ] Provide project scaffolding and starter templates containing valid Python-compatible Hertz syntax.

## 10. Security, reliability and supply chain

- [ ] Threat-model the compiler, runtime, package manager, registry and native extension boundary.
- [ ] Define secure defaults for TLS, certificate validation, randomness and cryptographic APIs.
- [ ] Audit dependencies for known vulnerabilities and licenses.
- [ ] Verify package checksums/signatures and publisher provenance during installation.
- [ ] Define sandboxing and permission boundaries for untrusted Hertz programs.
- [ ] Document safe subprocess and filesystem practices.
- [ ] Fuzz parser, type checker, package metadata, serialization and runtime boundaries.
- [ ] Test malformed input, resource exhaustion and denial-of-service cases.
- [ ] Publish vulnerability reporting, response and supported-version policies.
- [ ] Document unsafe/native interoperability boundaries and developer responsibilities.

## 11. Performance, observability and platform support

- [ ] Establish reproducible compiler benchmarks for parse, check, compile, link, incremental rebuild and peak memory.
- [ ] Establish runtime benchmarks for startup, throughput, latency, memory and allocation behavior.
- [ ] Compare against identified baselines using equivalent workloads and settings.
- [ ] Add profiler integration and runtime performance diagnostics.
- [ ] Test optimization correctness independently from performance claims.
- [ ] Track compile time, binary size and runtime memory as release metrics.
- [ ] Define behavior for out-of-memory conditions and resource exhaustion.
- [x] Stabilize and publish the current Linux x86_64 GNU and Windows x86_64 MSVC v0.0.3 release targets.
- [ ] Define tiered platform/architecture support levels.
- [>] Add macOS after runtime and linker contracts stabilize.
- [>] Add ARM64 after ABI and code generation validation.
- [>] Evaluate WebAssembly and mobile as separate target projects with explicit constraints.
- [ ] Publish signed/checksummed artifacts and install/uninstall and upgrade/rollback guidance.
- [ ] Define stable, preview and nightly channels if needed.

## 12. Documentation, community, HME and self-hosting

- [x] Maintain product vision, language specification, type-system, runtime, compiler, Python compatibility, performance, ecosystem and conformance design documents under `docs/`.
- [x] Maintain a release roadmap, decision log, compatibility matrix and v0.0.3 installation/scope documentation.
- [ ] Publish a getting-started tutorial and complete first-project walkthrough.
- [ ] Publish a cohesive language reference and standard-library API reference as features stabilize.
- [ ] Keep runnable examples for every stable language and library feature.
- [x] Publish contributor workflow and review requirements in `CONTRIBUTING.md`; named maintainer/owner assignments remain pending.
- [x] Define an RFC/design proposal process and template under `docs/rfcs/`.
- [x] Publish `CODE_OF_CONDUCT.md` and `SECURITY.md`; detailed governance/maintainer succession policy remains pending.
- [ ] Define release cadence, support windows and deprecation policy.
- [ ] Define HME scope, supported source versions and migration safety guarantees.
- [ ] Implement HME dry-run, diff preview, backups, rollback and behavior-preservation tests.
- [ ] Define the self-hosting milestone and minimum language/runtime features required.
- [ ] Build a reproducible bootstrap compiler strategy and compare bootstrap stages.
- [ ] Verify a self-hosted compiler can rebuild itself and pass the same conformance suite.
- [ ] Document bootstrap trust, compiler provenance and recovery.

## 13. Shared definition of done and release gates

A feature or standard-library module is complete only when all applicable criteria below are satisfied. These criteria apply once to every section; do not copy them into individual task descriptions.

- [ ] Design/specification and public behavior are reviewed and documented.
- [ ] Implementation exists in the correct compiler, runtime, standard-library or tooling component.
- [ ] Supported Python-compatible source examples compile and execute.
- [ ] Positive, negative, boundary and regression tests cover the public behavior.
- [ ] Compatibility tests distinguish grammar acceptance from semantic and runtime behavior.
- [ ] Documentation and runnable examples match the implementation.
- [ ] CI passes on every platform declared supported for the feature.
- [ ] Security, resource and error behavior are documented where relevant.
- [ ] Compatibility matrix and module manifest accurately reflect actual support.
- [ ] Release evidence is attached to the exact commit.

### Maturity gates

- [ ] **Alpha:** Hertz-owned frontend direction, stable diagnostics, expanding runtime, module-system prototype and conformance infrastructure.
- [ ] **Beta:** Usable build/package workflow, core standard library, formatter/linter/test runner, debugger/LSP baseline and cross-platform validation.
- [ ] **Release candidate:** Release language specification frozen, compatibility suite passes, migration/deprecation policy published, security review complete and release artifacts reproducible.
- [ ] **1.0:** Stable language/runtime/ABI contracts, documented support policy, complete installation and developer workflow, reliable package ecosystem and no known release-blocking correctness or security defects.

## 14. Project tracking and source of truth

- [x] Keep this checklist at repository root as `task.md`.
- [x] Keep detailed architecture and design decisions in `docs/` rather than repeating their full contents here.
- [~] Add canonical architecture, RFC, contribution and security policy links; individual task-to-crate mappings, accountable owners and milestone assignments remain pending.
- [~] Keep current v0.0.5 frontend, strict type policy and compatibility matrix aligned; release notes and remaining roadmap sections still require per-feature updates.
- [x] Add automated inventory validation so CI fails if any of the 50 required standard-library modules is missing or duplicated.
- [ ] Review and update statuses using implementation and test evidence at every milestone.

---

## Current next priorities

These are sequencing priorities, not a replacement for the full checklist:

1. [ ] Finalize the v0.0.5 syntax-profile, type-system and runtime contracts.
2. [x] Build and connect the Hertz-owned lexer, AST and parser for the selected profile; continue expanding the profile conformance corpus.
3. [ ] Add source spans to typed HIR, lower typed HIR into MIR and enforce MIR verification before Cranelift.
4. [ ] Specify and implement the runtime ABI, value representation and memory ownership model.
5. [ ] Implement the selected-profile import syntax and deterministic Hertz module resolution.
6. [ ] Expand static semantics with flow analysis and well-defined numeric/string semantics.
7. [ ] Implement core runtime and standard-library modules in dependency-aware phases; retain all 50 module inventory entries.
8. [ ] Add formatter, linter, test runner, LSP and debugger against stable compiler interfaces.
9. [ ] Expand security, grammar conformance, performance and supported-platform validation.
10. [ ] Progress toward HME and self-hosting only after language/runtime foundations are stable.

### 2026-12-27 — v0.0.5 verification update

- Full Linux verification passed: formatting, Clippy with warnings denied, all 104 workspace unit/integration tests, optimized release build, actionlint, shell installer syntax, changelog validator, task inventory validator and compatibility matrix JSON validation.
- Cross-target cargo check passed for x86_64-pc-windows-msvc, x86_64-pc-windows-gnu and x86_64-unknown-linux-musl, including all workspace targets and features.
- The Linux installer was tested against the published v0.0.4 release in an isolated temporary install directory; hz self-update --check correctly refused to downgrade the v0.0.5 development build to v0.0.4.
- Windows hosted tests, PowerShell installer execution and Windows native link/run tests remain required before release publication.

- Repository metadata checks (changelog/version/date validation, compatibility matrix targets and mandatory standard-library inventory) now run as Rust integration tests. Removed Python-based CI validators and Python setup from CI/release workflows.


## 15. Repository engineering automation and platform hardening

Workflow files are implementation; green hosted runs are verification. Do not mark platform support complete from a workflow definition alone.

### P0 — CI and supply-chain baseline
- [ ] Pin every third-party GitHub Action used by CI, release and security workflows to a verified full commit SHA.
- [ ] Keep CI token permissions read-only and scope write permissions to dedicated jobs.
- [ ] Run locked Rust formatting, Clippy, tests and release builds.
- [ ] Validate the machine-readable compatibility matrix in CI.
- [ ] Run RustSec cargo audit on Cargo changes and weekly.
- [ ] Add Linux ARM64 compiler-host build validation; keep release publishing disabled until ARM64 native linking is implemented.
- [ ] Add macOS ARM64 compiler-host build validation without claiming Hertz program linker support.
- [ ] Extend the Linux installer only after an ARM64 native-linker implementation and release artifact are verified.
- [ ] Verify release archives, checksums, extraction and CLI execution on every published target.

### P1 — Compiler robustness
- [ ] Add a reproducible parser fuzz target and scheduled fuzz workflow.
- [ ] Expand fuzzing to semantic analysis, MIR and code generation with bounded, valid generators.
- [ ] Add scheduled Miri tests for pure Rust compiler components.
- [ ] Expand positive, negative, boundary and regression fixtures for the selected Hertz syntax profile.
- [ ] Add Python 3.14 selected-profile conformance coverage without claiming full Python compatibility.
- [ ] Establish stable benchmark baselines, variance reporting and non-flaky regression thresholds.
- [ ] Evaluate sanitizer and Miri findings; fix issues before enabling stricter gates.

### P1 — Contributor automation
- [ ] Add structured bug and feature issue forms.
- [ ] Auto-assign bug reports to the repository maintainer.
- [ ] Welcome first-time contributors with contribution and test guidance.
- [ ] Label PRs by changed files using existing repository labels.
- [ ] Validate conventional PR titles.
- [ ] Add stale issue reminders only after defining exemptions and maintainer policy.

### P2 — Future platform and release maturity
- [ ] Implement and validate Mach-O native linking before publishing macOS Hertz program binaries.
- [ ] Evaluate Windows ARM64 and Linux ARM64 musl only after linker/toolchain support is demonstrated.
- [ ] Add release provenance/attestation and verify artifacts from the exact release tag.
- [ ] Add post-release installation smoke tests on clean environments.
- [ ] Add compatibility tests against dependent Hertz ecosystem repositories after their CI contracts are available.
