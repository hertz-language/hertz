# Hertz — Engineering Master Task List

**Purpose:** Single root-level execution checklist for the Hertz programming language. This file tracks completed work, current gaps and future implementation. Detailed design remains in the linked architecture documents under `docs/`.

**Current baseline:** v0.0.5 is the previous development baseline. v0.0.6 is under development as a strictly statically typed Hertz language with a selected Python-style syntax profile, a Hertz-owned Rust frontend, explicit Any semantics and CLI distribution tooling. Hertz is not a complete Python implementation, general-purpose runtime or standard library.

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


## Contributor experience programme — December 2026 review

Scope: prepare the compiler repository for external contributors without weakening Hertz language, compiler, ABI, ownership, security or testing requirements. This programme is tracked separately from compiler feature delivery.

### P0 — First contribution path
- [ ] C-001 Rewrite CONTRIBUTING.md as a progressive guide; retain links to the full language specification and engineering policies.
- [ ] C-002 Add docs/CONTRIBUTOR_GUIDE.md with project overview, contributor tracks, environment setup, architecture map, validation commands and PR workflow.
- [ ] C-003 Add a first-contribution quickstart covering fork, clone, branch, focused change, tests and PR.
- [ ] C-004 Add .devcontainer/devcontainer.json for GitHub Codespaces and VS Code Dev Containers using the pinned Rust toolchain and required native build prerequisites.
- [ ] C-005 Add reproducible setup/validation scripts and verify they match CI commands.
- [ ] C-006 Add .github/ISSUE_TEMPLATE/config.yml with documentation, discussion and private security links.
- [ ] C-007 Add structured bug report issue form.
- [ ] C-008 Add feature/RFC proposal issue form that explains when an RFC is required.
- [ ] C-009 Add documentation issue form for incorrect, missing or unclear material.
- [ ] C-010 Add community/discussion links to README and contributor guide.

### P0 — Issue discovery and contribution workflow
- [ ] C-011 Define and document labels for type, difficulty, skill and workflow state.
- [ ] C-012 Create a curated beginner issue backlog with reproducible tasks and acceptance criteria.
- [ ] C-013 Create help-wanted tasks for intermediate and advanced contributors.
- [ ] C-014 Add standalone documentation and example contribution tasks.
- [ ] C-015 Define difficulty labels: beginner, intermediate and advanced; use good first issue only for verified approachable tasks.
- [ ] C-016 Define skill labels: Rust, compiler, parser, semantic analysis, MIR, runtime, CLI, testing, docs, CI.
- [ ] C-017 Verify issue config and contact links on GitHub.
- [ ] C-018 Review and refine first-time contributor workflow; verify fork PR behavior, permissions and non-spammy messaging.
- [ ] C-019 Improve PR review checklist with reproducibility, tests, compatibility and documentation expectations.
- [ ] C-020 Create organization Project V2 board and views; requires GitHub Projects administration/UI because current connector does not expose Projects mutations.

### P1 — Mentoring and contributor retention
- [ ] C-031 Define recognition criteria based on meaningful merged contributions, reviews, testing, documentation and community support.
- [ ] C-032 Publish first-merged-PR recognition process.
- [ ] C-033 Define monthly contributor spotlight process with opt-in and factual attribution.
- [ ] C-034 Publish technical contribution highlights based on actual changes.
- [ ] C-035 Add contributor profile and source attribution policy.
- [ ] C-036 Define maintainer progression, expectations and review process.
- [ ] C-037 Define technical area ownership and backup reviewers.
- [ ] C-038 Track first-time contributors, repeat contributors, merged external PRs and review latency.

### Guardrails
- [ ] Do not invent issues, contributors, profiles, project membership or completed contributions.
- [ ] Do not use issue volume or commit count as a proxy for quality.
- [ ] Keep RFC gates for syntax, semantics, type system, runtime ABI, package format and standard-library API changes.
- [ ] Do not label incomplete or ambiguous tasks as good first issue.
- [ ] Verify all setup instructions on a clean development environment before marking complete.
- [ ] Do not merge feature branches into protected branches without reviewing ancestry, conflicts, CI and compatibility.


---

## v0.0.6 scope reset — practical foundational release

**Decision:** v0.0.6 is a small, reliable compiler/toolchain release. The reduced release contract and exact blockers in [docs/versions/v0.0.6.md](docs/versions/v0.0.6.md) supersede the earlier broad 100-task release objective wherever they conflict.

Release-supported scope is limited to the implemented typed Python-style syntax profile, scalar static typing, direct function calls, supported control flow, native scalar/float compilation and linking, hz CLI workflows, source diagnostics, and conservative Copy/Move safety. Each claim still requires passing end-to-end evidence.

The following are explicitly moved to v0.0.7 and are not v0.0.6 blockers: managed-value ABI/native strings and bytes, native collections and advanced generics, indirect calls/closures, multi-module symbol integration/linking, executable classes/objects, inheritance/dispatch, source borrowing/native reference lowering/full NLL, partial moves/drop flags/advanced destruction, and Hertz-source networking/HTTP/JSON/file APIs. Existing code and design work is preserved; unsupported paths must remain clearly rejected or labelled experimental.

**Current exact blockers:** B01 (MIR regressions) and B02 (Clippy) are resolved locally. B03 Linux qualification is partial: 210 workspace tests, all-target/all-feature Clippy, GNU release build, validation script and the native v0.0.6 fixture pass locally; hosted musl qualification remains. B04 Windows hosted qualification and B05 release archive/checksum/install/upgrade verification remain open; B06 documentation consistency is resolved locally; B07 version/repository audit is partial pending an approved commit and tag. See V06-B01–V06-B07 in the detailed register.

**Focused checklist:** HZ06-101–HZ06-120 in the detailed register is now the active v0.0.6 checklist. The former HZ06-001–HZ06-100 work is retained as historical planning/backlog and is not a hidden release gate. The full ownership architecture remains normative for future releases.

### Active v0.0.6 release checklist

- [~] HZ06-101 Freeze the reduced syntax and semantic compatibility profile.
- [~] HZ06-102 Verify scalar type checking, assignment and return contracts.
- [~] HZ06-103 Verify direct function calls and supported argument/return types.
- [~] HZ06-104 Verify branches, loops and control-flow joins.
- [~] HZ06-105 Verify native integer/boolean/scalar compilation and execution.
- [~] HZ06-106 Verify native binary64 float compilation and execution.
- [~] HZ06-107 Verify object emission, linking and executable generation.
- [~] HZ06-108 Verify hz parse/check/compile/link/run and error exit behavior.
- [~] HZ06-109 Verify source-located parser and semantic diagnostics.
- [~] HZ06-110 Verify Copy/Move classification for the supported value subset.
- [~] HZ06-111 Verify use-after-move rejection and valid reinitialization.
- [~] HZ06-112 Verify conservative ownership behavior across supported branches/loops.
- [~] HZ06-113 Run supported-feature positive and negative regression corpus (210 workspace tests and native qualification fixture pass locally; hosted CI execution pending).
- [x] HZ06-114 Align compatibility matrix and user documentation with the reduced scope; release-facing docs and repository contract checks are aligned.
- [x] HZ06-115 Resolve MIR failures and Clippy errors (53/53 MIR tests; workspace Clippy clean).
- [~] HZ06-116 Pass full Linux workspace tests, Clippy and release build (local GNU x86_64 passes; hosted musl evidence pending).
- [ ] HZ06-117 Pass Windows supported-feature build/test/link/run qualification.
- [ ] HZ06-118 Produce release archives and SHA-256 checksums.
- [ ] HZ06-119 Verify clean install and upgrade workflows for published artifacts.
- [ ] HZ06-120 Publish v0.0.6 only after all release blockers are closed.

Acceptance details: [docs/v0.0.6-test-plan.md](docs/v0.0.6-test-plan.md). Exact blocker exit criteria: [docs/versions/v0.0.6.md](docs/versions/v0.0.6.md).


---

## Hertz v0.0.6 — Runtime, language and native object model

**Historical broad goal (superseded by the practical scope reset above):** expand Hertz beyond the current scalar compiler subset with a versioned native runtime ABI, strings/bytes, collections, multi-module programs, typed classes/objects and foundational Hertz-native networking, HTTP and JSON APIs. These advanced capabilities are now tracked for v0.0.7.

**Constraints:** Hertz source remains statically typed Python-style syntax. No custom syntax, CPython/Python runtime dependency, generated C fallback or Rust implementation hidden behind a Hertz-facing API. Rust remains valid for compiler/runtime internals. Crest application/framework code must be native Hertz source once the required features are executable.

**Current implementation boundary:** native float and the earlier scalar compiler subset exist; Rust-internal managed-value/network primitives, ownership-aware MIR foundations, source-level local-borrow lowering, module graph/export validation and declaration-level class checking have partial implementations. They do not yet establish complete Hertz-source/native support. Task statuses below are evidence-based and must remain synchronized with `docs/versions/v0.0.6.md`.

### Deferred broad-scope backlog — moved to v0.0.7 (HZ06-001–090)
- [ ] HZ06-001 Specify a versioned native runtime ABI, calling convention, symbol rules and platform contract. **Status: PARTIAL · Blocker: B02**
- [ ] HZ06-002 Define runtime value representations for scalars, strings, bytes, collections, functions and objects. **Status: PARTIAL · Blocker: B02**
- [ ] HZ06-003 Specify owned, borrowed and transferred values, lifetimes and aliasing rules. **Status: PARTIAL · Blocker: B02**
- [ ] HZ06-004 Implement aligned runtime allocation/deallocation with explicit failure behavior. **Status: PENDING · Blocker: B02**
- [ ] HZ06-005 Implement owned UTF-8 string storage with length and capacity. **Status: PARTIAL · Blocker: B02**
- [ ] HZ06-006 Implement owned byte-buffer storage with length and capacity. **Status: PARTIAL · Blocker: B02**
- [ ] HZ06-007 Define ownership transfer and cleanup for arguments, return values and temporaries. **Status: PARTIAL · Blocker: B02**
- [ ] HZ06-008 Define runtime error/status representation and propagation across generated-code boundaries. **Status: PARTIAL · Blocker: B02**
- [ ] HZ06-009 Add ABI layout, ownership, allocation-failure and cross-platform contract tests. **Status: PARTIAL · Blocker: B02**
- [ ] HZ06-010 Document ABI versioning, initialization, shutdown and generated-program linkage. **Status: PARTIAL · Blocker: B02**

### Phase 2 — Native strings and bytes (HZ06-011–020)
- [ ] HZ06-011 Add Cranelift lowering for Hertz str values through the runtime ABI. **Status: PENDING · Blocker: B03/B04**
- [ ] HZ06-012 Support typed string parameters and return values in native calls. **Status: PENDING · Blocker: B03/B04**
- [ ] HZ06-013 Implement string literals, constants and UTF-8 lifetime behavior. **Status: PENDING · Blocker: B03/B04**
- [ ] HZ06-014 Implement string concatenation and equality with correct ownership. **Status: PARTIAL · Blocker: B03/B04**
- [ ] HZ06-015 Implement string length, indexing and slicing with specified Unicode semantics. **Status: PENDING · Blocker: B03/B04**
- [ ] HZ06-016 Implement string iteration and bounds/error behavior. **Status: PENDING · Blocker: B03/B04**
- [ ] HZ06-017 Implement bytes literals, parameters, returns, equality and concatenation. **Status: PARTIAL · Blocker: B03/B04**
- [ ] HZ06-018 Implement bytes length, indexing, slicing and iteration. **Status: PARTIAL · Blocker: B03/B04**
- [ ] HZ06-019 Add Unicode, boundary, ownership and native execution regression tests. **Status: PENDING · Blocker: B03/B04**
- [ ] HZ06-020 Update language specification, compatibility matrix and runnable examples. **Status: PENDING · Blocker: B03/B04**

### Phase 3 — Collections and generic types (HZ06-021–030)
- [ ] HZ06-021 Specify collection typing, mutation, equality, hashing and ownership semantics. **Status: PARTIAL · Blocker: B05/B06**
- [ ] HZ06-022 Implement native list representation, allocation and destruction. **Status: PARTIAL · Blocker: B05/B06**
- [ ] HZ06-023 Implement list indexing, assignment, append and length with bounds checks. **Status: PENDING · Blocker: B05/B06**
- [ ] HZ06-024 Implement list iteration and mutation-during-iteration policy. **Status: PENDING · Blocker: B05/B06**
- [ ] HZ06-025 Implement native dictionary representation, hashing and key equality. **Status: PARTIAL · Blocker: B05/B06**
- [ ] HZ06-026 Implement dictionary lookup, insertion, update, removal and membership. **Status: PARTIAL · Blocker: B05/B06**
- [ ] HZ06-027 Implement tuple typing, representation and access semantics. **Status: PARTIAL · Blocker: B05/B06**
- [ ] HZ06-028 Implement set representation and required hashing/equality behavior. **Status: PENDING · Blocker: B05/B06**
- [ ] HZ06-029 Implement minimum generic type checking/inference required by supported collections. **Status: PENDING · Blocker: B05/B06**
- [ ] HZ06-030 Add collection ownership, aliasing, mutation, hashing and native execution tests. **Status: PENDING · Blocker: B05/B06**

### Phase 4 — Functions and callable values (HZ06-031–040)
- [ ] HZ06-031 Specify function values, callable types and invocation semantics. **Status: PENDING · Blocker: B07**
- [ ] HZ06-032 Implement function references and indirect native calls. **Status: PENDING · Blocker: B07**
- [ ] HZ06-033 Type-check callable signatures and indirect-call arguments/returns. **Status: PENDING · Blocker: B07**
- [ ] HZ06-034 Specify closure capture and environment ownership rules. **Status: PENDING · Blocker: B07**
- [ ] HZ06-035 Implement closure environments and captured-variable access. **Status: PENDING · Blocker: B07**
- [ ] HZ06-036 Implement positional default arguments with deterministic evaluation. **Status: PENDING · Blocker: B07**
- [ ] HZ06-037 Implement keyword arguments and argument binding for the supported syntax profile. **Status: PENDING · Blocker: B07**
- [ ] HZ06-038 Specify and implement supported decorator semantics, if included in the profile. **Status: PENDING · Blocker: B07**
- [ ] HZ06-039 Add diagnostics for invalid calls and missing, extra or incompatible arguments. **Status: PENDING · Blocker: B07**
- [ ] HZ06-040 Add direct/indirect call, closure, default and keyword-binding tests. **Status: PENDING · Blocker: B07**

### Phase 5 — Modules and imports (HZ06-041–050)
- [ ] HZ06-041 Define module identity, package layout and module initialization semantics. **Status: PARTIAL · Blocker: B08**
- [ ] HZ06-042 Add semantic support for the selected Python-style import syntax. **Status: PARTIAL · Blocker: B08**
- [ ] HZ06-043 Add semantic support for selected from-import syntax. **Status: PARTIAL · Blocker: B08**
- [ ] HZ06-044 Implement deterministic source-module resolution and unresolved-module diagnostics. **Status: PARTIAL · Blocker: B08**
- [ ] HZ06-045 Build dependency graph, cycle detection and initialization ordering. **Status: PARTIAL · Blocker: B08**
- [ ] HZ06-046 Implement cross-module symbol lookup and visibility rules. **Status: PENDING · Blocker: B08**
- [ ] HZ06-047 Link native objects across modules with stable symbols and duplicate detection. **Status: PENDING · Blocker: B08**
- [ ] HZ06-048 Define circular-import behavior and reject unsupported cycles deterministically. **Status: PARTIAL · Blocker: B08**
- [ ] HZ06-049 Load standard-library modules through the same documented module interface. **Status: PENDING · Blocker: B08**
- [ ] HZ06-050 Add multi-file compile/run, import failure, cycle and reproducible-build tests. **Status: PENDING · Blocker: B08**

### Phase 6 — Class and object type system (HZ06-051–060)
- [ ] HZ06-051 Specify supported class grammar and add class declarations to semantic IR. **Status: PARTIAL · Blocker: B09**
- [ ] HZ06-052 Add nominal class types and class symbol tables. **Status: PARTIAL · Blocker: B09**
- [ ] HZ06-053 Implement typed class fields and field validation. **Status: PARTIAL · Blocker: B09**
- [ ] HZ06-054 Implement instance types and object-valued variable checking. **Status: PARTIAL · Blocker: B09**
- [ ] HZ06-055 Implement self parameter semantics and instance-method validation. **Status: PARTIAL · Blocker: B09**
- [ ] HZ06-056 Implement method declarations and signature checking. **Status: PARTIAL · Blocker: B09**
- [ ] HZ06-057 Implement method lookup and missing/ambiguous member diagnostics. **Status: PENDING · Blocker: B09**
- [ ] HZ06-058 Implement __init__ validation and constructor semantics. **Status: PARTIAL · Blocker: B09**
- [ ] HZ06-059 Validate field initialization, definite assignment and field types. **Status: PENDING · Blocker: B09**
- [ ] HZ06-060 Add semantic tests for classes, fields, methods, constructors and self. **Status: PARTIAL · Blocker: B09**

### Phase 7 — Native object runtime and code generation (HZ06-061–070)
- [ ] HZ06-061 Specify object layout, field offsets, alignment and runtime type metadata. **Status: PENDING · Blocker: B10**
- [ ] HZ06-062 Implement object allocation and initialization through the runtime ABI. **Status: PENDING · Blocker: B10**
- [ ] HZ06-063 Implement generated field reads with type/layout validation. **Status: PENDING · Blocker: B10**
- [ ] HZ06-064 Implement generated field writes with ownership and mutation checks. **Status: PENDING · Blocker: B10**
- [ ] HZ06-065 Implement constructor invocation and __init__ execution. **Status: PENDING · Blocker: B10**
- [ ] HZ06-066 Implement generated instance-method calls using the defined ABI. **Status: PENDING · Blocker: B10**
- [ ] HZ06-067 Implement object ownership transfer, move behavior and aliasing restrictions. **Status: PENDING · Blocker: B10**
- [ ] HZ06-068 Implement deterministic object destruction and field cleanup. **Status: PENDING · Blocker: B10**
- [ ] HZ06-069 Test allocation failure, partial initialization and cleanup. **Status: PENDING · Blocker: B10**
- [ ] HZ06-070 Prove classes, fields, constructors and methods compile, link and execute natively. **Status: PENDING · Blocker: B10**

### Phase 8 — Core object-oriented semantics (HZ06-071–080)
- [ ] HZ06-071 Specify and implement single inheritance and initialization order. **Status: PENDING · Blocker: B10**
- [ ] HZ06-072 Implement inherited field lookup and layout compatibility. **Status: PENDING · Blocker: B10**
- [ ] HZ06-073 Implement inherited method lookup and dispatch. **Status: PENDING · Blocker: B10**
- [ ] HZ06-074 Implement override validation and signature compatibility. **Status: PENDING · Blocker: B10**
- [ ] HZ06-075 Specify and implement static methods. **Status: PENDING · Blocker: B10**
- [ ] HZ06-076 Specify and implement class methods if included in the v0.0.6 profile. **Status: PENDING · Blocker: B10**
- [ ] HZ06-077 Specify class-level fields and initialization/lifetime semantics. **Status: PENDING · Blocker: B10**
- [ ] HZ06-078 Define access-control semantics; do not claim privacy where only naming conventions exist. **Status: PENDING · Blocker: B10**
- [ ] HZ06-079 Define object identity and equality, including default behavior. **Status: PENDING · Blocker: B10**
- [ ] HZ06-080 Test inheritance, override, dispatch, identity, equality and access control. **Status: PENDING · Blocker: B10**

### Phase 9 — Foundational standard-library runtime APIs (HZ06-081–090)
- [ ] HZ06-081 Expose bounded TCP listener/stream primitives through a stable Hertz-native API. **Status: PARTIAL · Blocker: B11**
- [ ] HZ06-082 Expose HTTP parsing and response serialization through Hertz-native APIs with existing safety limits. **Status: PARTIAL · Blocker: B11**
- [ ] HZ06-083 Implement JSON parsing into supported Hertz values with structured errors. **Status: PARTIAL · Blocker: B11**
- [ ] HZ06-084 Implement deterministic JSON serialization from supported Hertz values. **Status: PARTIAL · Blocker: B11**
- [ ] HZ06-085 Implement URL parsing, path handling and query parsing/encoding. **Status: PARTIAL · Blocker: B11**
- [ ] HZ06-086 Implement file read/write and stream primitives with explicit ownership/errors. **Status: PENDING · Blocker: B11**
- [ ] HZ06-087 Implement environment-variable and process-argument access. **Status: PENDING · Blocker: B11**
- [ ] HZ06-088 Implement timeout and duration primitives for networking and I/O. **Status: PARTIAL · Blocker: B11**
- [ ] HZ06-089 Ensure APIs use Hertz-owned types and require no Python, CPython or Pydantic. **Status: PENDING · Blocker: B11**
- [ ] HZ06-090 Add native integration tests for TCP, HTTP, JSON, URL, files, environment and timeouts. **Status: PENDING · Blocker: B11**

### Phase 10 — v0.0.6 quality and release engineering (HZ06-091–100)
- [ ] HZ06-091 Update workspace, package and CLI version metadata to 0.0.6 consistently. **Status: PARTIAL · Blocker: B12**
- [ ] HZ06-092 Update normative language/runtime/ABI specifications and compatibility matrix. **Status: PARTIAL · Blocker: B12**
- [ ] HZ06-093 Add end-to-end fixtures for strings, bytes, collections, imports, classes and objects. **Status: PENDING · Blocker: B12**
- [ ] HZ06-094 Add ownership, memory-safety, allocation-failure and resource-exhaustion suites. **Status: PENDING · Blocker: B12**
- [ ] HZ06-095 Pass formatting, Clippy with warnings denied, all workspace tests and release builds. **Status: PARTIAL · Blocker: B12**
- [ ] HZ06-096 Verify Linux x86_64 native compile/link/run and installer upgrade paths. **Status: PENDING · Blocker: B12**
- [ ] HZ06-097 Verify Windows x86_64 native compile/link/run and PowerShell installer paths on Windows CI. **Status: PENDING · Blocker: B12**
- [ ] HZ06-098 Generate release archives, SHA-256 checksums, changelog and reproducible evidence. **Status: PENDING · Blocker: B12**
- [ ] HZ06-099 Publish and verify v0.0.6 tag/release only after all release gates pass. **Status: PENDING · Blocker: B12**
- [ ] HZ06-100 Install published artifacts, run acceptance suite, verify checksums and record remaining gaps. **Status: PENDING · Blocker: B12**

### v0.0.6 dependency order and release policy

1. Runtime ABI and ownership (HZ06-001–010).
2. Strings and bytes (HZ06-011–020).
3. Collections (HZ06-021–030).
4. Callable values and modules (HZ06-031–050).
5. Class typing (HZ06-051–060).
6. Native object runtime/codegen (HZ06-061–070).
7. Object-oriented semantics (HZ06-071–080).
8. Hertz-native standard-library APIs (HZ06-081–090).
9. Cross-platform verification and release (HZ06-091–100).

**Mandatory acceptance program:** a typed Hertz program defining a class with typed fields, an __init__ method, an instance method, string fields and a main() -> int entrypoint must pass parsing, semantic checking, lowering, native compilation, linking and execution. Parsing or hz check alone is not acceptance evidence. Add equivalent executable fixtures for imports, collections, JSON and HTTP APIs.

**Out of scope:** complete Python compatibility; CPython fallback; multiple inheritance and metaclasses; unrestricted reflection; a full async scheduler; HTTP/2, WebSockets and TLS unless separately approved; complete FastAPI parity; and Crest v0.0.1 release. These require separate design and release gates.

**Status rule:** all HZ06 tasks begin pending. Change a checkbox only after implementation exists and acceptance evidence is recorded. Preserve all prior task history and the contributor programme.


### v0.0.6 test-plan reference

- [x] Add `docs/v0.0.6-test-plan.md` with explicit acceptance conditions for all 100 HZ06 tasks, including unit, negative, boundary, ownership, security, integration, native end-to-end and cross-platform requirements. The test plan is a specification; individual tests remain pending until executable fixtures are implemented and pass.


### v0.0.6 implementation progress — 2026-12-29

- [x] Add Rust-internal bytes concatenation, tuple access, dictionary get/insert/replace/remove, Unicode string slicing and byte slicing.
- [x] Add bounded Rust-internal JSON parsing/serialization with malformed-input, input/output-limit, unsupported-value and round-trip tests.
- [x] Add Rust-internal absolute URL/origin-form parsing, repeated query-key handling, percent-decoding and invalid-encoding tests.
- [x] Strengthen HTTP parser rejection of control characters, duplicate headers, invalid lengths, malformed request lines, oversized headers and trailing bytes.
- [x] Add HTTP + JSON runtime integration tests, including oversized-body rejection.
- [ ] Expose these runtime APIs through the stable generated-code ABI and Hertz source modules; Rust-internal tests do not satisfy this requirement.
- [ ] Complete compiler features, all remaining HZ06 acceptance conditions, platform validation and release gates before publishing v0.0.6.


### v0.0.6 implementation continuation — 2026-12-31

- [x] Bump the workspace package version and lockfile to 0.0.6; all nine workspace crates resolve as 0.0.6.
- [x] Align active CLI, installation, README and compatibility-matrix development metadata with v0.0.6; preserve historical v0.0.5 release records.
- [x] Extend normal-return drop elaboration with CFG definite-initialization analysis so each return block receives drops only for locals proven initialized on every path reaching that exit.
- [x] Add an ownership fixture integration harness that exercises source lowering, semantic checking, MIR lowering and MIR verification for positive fixtures, and asserts stable diagnostic codes for negative fixtures. Tests are authored but intentionally not executed during the implementation-first phase.
- [x] Add parsing for `dict[K, V]` type annotations in the semantic frontend. Runtime collection construction, indexing and native code generation remain incomplete.
- [ ] Complete the remaining HZ06 implementation targets before beginning the full validation/qualification phase; do not publish or tag v0.0.6 during implementation.

### Additional v0.0.6 compiler progress — 2026-12-29

- [x] Implement native IEEE-754 binary64 float ABI in Cranelift: F64 signatures/locals, float literals, arithmetic, unary negation and comparisons.
- [x] Add Linux native compile-link-run coverage for float parameter/return ABI, arithmetic and comparisons.
- [x] Update compatibility matrix and compiler architecture documentation to reflect verified float support.


## Deferred v0.0.7 blocker-resolution architecture (historical v0.0.6 plan)

**Master objective:** every v0.0.6 feature must pass the real Hertz pipeline:
Hertz source → Parser → Semantic Analysis → MIR → Cranelift → Runtime ABI → Native Executable.

The 100 HZ06 task IDs remain canonical. B01–B12 are blocker workstreams mapped onto those tasks, not replacement IDs.

### Master blocker register

| Blocker | Priority | Resolution | HZ06 mapping | Status |
|---|---|---|---|
| B01 | P0 | Restore task history, 50-module inventory and repository contracts | Repository-wide; HZ06-092/095 | Resolved locally; validation passes |
| B02 | P0 | Complete runtime ABI, calling convention, errors and native linkage | HZ06-001–010 | In progress |
| B03 | P0 | Native string lowering and deterministic ownership | HZ06-011–016 | In progress |
| B04 | P0 | Native bytes representation and operations | HZ06-017–020 | In progress |
| B05 | P1 | Native list/dict/tuple/set operations and cleanup | HZ06-021–028 | In progress |
| B06 | P1 | Generic type resolution and checking | HZ06-029–030 | In progress |
| B07 | P1 | Callable values, closures and argument binding | HZ06-031–040 | In progress |
| B08 | P1 | Module resolution, dependency graph and native linking | HZ06-041–050 | In progress |
| B09 | P1 | Class declarations, nominal types, fields and methods | HZ06-051–060 | In progress |
| B10 | P1 | Native object layout, allocation, methods and destruction | HZ06-061–080 | In progress |
| B11 | P1 | Hertz-source standard-library bindings over runtime APIs | HZ06-081–090 | In progress |
| B12 | P0 | Cross-platform qualification and release gates | HZ06-091–100 | In progress |

### Dependency-ordered milestones

1. **M1 — Repository and ownership foundation:** B01, then ownership-aware type classification, move/initialization analysis, MIR ownership representation and ABI design.
2. **M2 — Runtime ABI and native values:** B02, B03 and B04. ABI layout and ownership contracts must be frozen before compiler lowering.
3. **M3 — Collections and generics:** B05 and B06, with deterministic destruction and compiler-enforced moves/borrows.
4. **M4 — Callables and modules:** B07 and B08. Closure captures must follow the same ownership model.
5. **M5 — Classes and objects:** B09 and B10. Begin with single classes and direct method dispatch; inheritance/dynamic dispatch follow only after the base object model works.
6. **M6 — Standard library:** B11. Expose only APIs with implemented Hertz types, stable ABI bindings and native tests.
7. **M7 — Release qualification:** B12. Linux and Windows must independently pass native acceptance.

Architecture/design and CI preparation may proceed in parallel, but implementation must respect these dependencies.

### Normative long-term ownership architecture (v0.0.7 implementation)

The ownership implementation is governed by docs/ownership.md. It is a compiler-enforced, Rust-inspired model; runtime reference counting alone is explicitly insufficient.

- None, bool, int and float are Copy. Small tuples are Copy only when all elements are Copy.
- str, bytes, lists, dictionaries, sets and user-defined class instances are non-Copy and move by default.
- Every non-Copy value has one active owner. Moves invalidate the source until reinitialization.
- Shared borrows permit multiple readers; mutable borrows are exclusive. Conflicts are checked for overlapping places.
- Begin with inferred local lifetimes and non-lexical lifetime analysis. Do not expose arbitrary lifetime parameters in this milestone.
- Ownership intent must survive semantic analysis into MIR. MIR verification must independently reject invalid ownership states.
- Deterministic destruction/drop elaboration is required for supported control-flow exits, including early returns and partial initialization.
- Use stack/register storage for Copy scalars and unique-owned heap allocations for dynamic values.
- ARC, weak references, advanced allocators, full partial moves, async ownership and unrestricted lifetime parameters remain deferred unless separately accepted.
- Do not claim full Rust-like ownership until compile-pass, compile-fail and native destruction tests all pass.

### Ownership implementation stages

| Stage | Scope | Release condition |
|---|---|---|
| O1 | Central Copy/non-Copy type properties; move and reinitialization rules | Existing ownership tests plus type-property tests pass |
| O2 | Definite initialization and branch/loop joins | Invalid path-dependent reads rejected |
| O3 | Borrow[T], MutableBorrow[T], overlap and conflict analysis | Shared/mutable borrow positive and negative tests pass |
| O4 | NLL and MIR ownership verification | Borrow lifetimes follow control flow; invalid MIR rejected |
| O5 | Drop elaboration and runtime destruction | Exactly-once cleanup on supported exits |
| O6 | Partial moves, closure ownership and advanced lifetimes | Separate acceptance gate; not a prerequisite for initial ownership subset |

### Blocker tracking and acceptance evidence

For every HZ06 task, record: blocker ID, priority, dependencies, implementation files, unit/negative/boundary tests, native integration tests, Linux/Windows evidence and a measurable acceptance condition. PARTIAL means internal or preparatory work exists but the task's end-to-end condition is unmet. COMPLETE requires passing acceptance evidence on every platform claimed for that task.

### Deferred broad-scope acceptance gates

- Restore the historical master task register and preserve all 50 standard-library inventory names.
- Complete runtime ABI integration and native linking; no unresolved runtime symbols.
- Prove compiler-enforced move/borrow rules and MIR ownership verification.
- Prove deterministic destruction for all supported owned values and control-flow exits.
- Run native fixtures for strings, bytes, collections, modules, classes, JSON and HTTP.
- Pass Linux and Windows native compile/link/run suites on actual runners.
- Synchronize version metadata, test counts, compatibility matrix and release artifacts.
- Do not tag or publish v0.0.6 while any mandatory P0/P1 blocker remains open.

### Current execution note

B01 repository recovery is now complete locally: the historical task register and all 50 inventory entries are restored, and the repository contract passes. Latest full workspace test result after loan-verifier hardening: 149 passed, 0 failed. Formatting, Clippy with warnings denied, release build and git diff --check also pass.

## Ownership implementation progress — 2026-12-31

The following ownership foundation work is implemented locally and validated, but must not be interpreted as completion of the full ownership architecture:

- Centralized Copy/Move type properties in `hertz-types` and recursive tuple classification.
- Added explicit `LocalAccess::{Copy, Move, SharedBorrow}` to MIR local reads.
- Lowering emits shared-borrow intent for comparisons and non-consuming built-ins; consuming contexts emit moves.
- MIR verifier validates access mode/type compatibility and performs CFG initialization/move-state propagation across branches and loops.
- Added `HRT3026` (invalid access mode), `HRT3028` (definite use after move), and `HRT3029` (possibly moved or uninitialized read) diagnostics.
- Added regression coverage for Copy/Move mismatch and branch-join move state.

Still outstanding before ownership can be called complete: borrow identities and regions, shared/mutable borrow conflict checking, NLL, reborrowing, projection-aware places and partial moves, drop flags, drop elaboration on all exits, and native runtime/ABI destruction integration. Do not mark the corresponding HZ06 tasks COMPLETE until these capabilities are implemented and independently tested.


### Ownership loan-verifier increment — 2026-12-31

- Added MIR `BorrowId`, `BorrowKind`, `BorrowRegion`, `BorrowRecord`, `Place` and `Projection` representations.
- Added `BorrowLocal`, `EndBorrow` and `MutatePlace` MIR instructions.
- Added CFG loan verification for unique IDs, metadata consistency, parent loan presence, shared/shared compatibility, shared/mutable and mutable/mutable conflicts, move/mutation conflicts, explicit loan termination, declared start-block validation and reachable region-end validation.
- Added conservative place overlap: distinct locals and different static field/constant-index projections are disjoint; unknown/dynamic projections remain overlapping.
- Cranelift codegen now explicitly rejects loan MIR until the ownership-aware native ABI is implemented; it will not silently treat a borrow as an ordinary load.
- Added tests for shared loans, conflicts, explicit loan end, move/mutation conflicts, place overlap, mutable-parent/shared-child reborrowing, incorrect region starts and loans remaining active across CFG joins. The MIR test suite now reports 29 passing tests.
- Added `docs/ownership-architecture.md` and `docs/ownership-testing.md` to record implemented capabilities, blocked frontend/NLL/runtime stages and required acceptance evidence.

Current stage status:

| Stage | Status | Evidence / blocker |
|---|---|---|
| O1 Copy/Move and local move tracking | PARTIAL | Existing type properties and MIR dataflow; field move paths not implemented |
| O2 CFG initialization / move joins | PARTIAL | Existing CFG tests; more loop/path-sensitive tests required |
| O3 MIR loan identities and conflict verification | PARTIAL | 26 MIR tests pass; loans are manually modeled and not emitted from Hertz source |
| O4 Source Borrow types, region inference and NLL | BLOCKED | Semantic IR lacks reference-valued expressions and backward reference liveness |
| O5 Drop flags, drop elaboration and native destruction | BLOCKED | No drop MIR or ownership-aware generated-code runtime ABI |
| O6 Field partial moves / closures / advanced lifetimes | BLOCKED | Class/member-place and closure infrastructure absent |

Do not mark these stages complete based on this MIR foundation. The compiler backend rejects the newly introduced borrow instructions pending the ABI work.


### Final ownership verifier hardening — 2026-12-31

- Corrected reborrow-suspension join semantics: a parent is treated as suspended only when it is suspended on every incoming path. This preserves conflicts on any path where the parent remains directly usable.
- Enforced that BorrowLocal is emitted in the loan declared region start block and that the declared end block is reachable from the creation block.
- Added regressions for wrong region start, shared reborrow from a mutable parent, and a loan ended on only one predecessor remaining active after the CFG join.
- MIR tests: 29 passing. Full workspace validation completed successfully: 149 tests passed, 0 failed; formatting check, Clippy with warnings denied, release build and repository validation passed.


### Final ownership implementation status — 2026-12-31

Validation evidence:
- Workspace tests: 149 passed, 0 failed.
- MIR tests: 29 passed, 0 failed.
- cargo fmt --all -- --check: passed.
- cargo clippy --workspace --all-targets --all-features -- -D warnings: passed.
- cargo build --workspace --release --locked: passed.
- scripts/validate.sh: passed.
- git diff --check: passed.

Ownership remains PARTIAL. The current loan checker is a manually constructible MIR foundation; ordinary Hertz source cannot yet express or propagate references. NLL, reference escape checking, field-sensitive move paths, drop flags/elaboration, generated cleanup, and the ownership-aware native ABI remain release blockers. The Cranelift backend rejects loan MIR instead of compiling it unsafely. No HZ06 ownership task is marked COMPLETE by this work.


### Source-level borrow annotation increment — 2026-12-31

- [x] Add `Borrow[T]` and `MutableBorrow[T]` variants to the existing Hertz type algebra; shared references classify as Copy, mutable references as Move, and the reference bindings themselves do not require destruction.
- [x] Extend the Python-compatible parser expression postfix handling to parse nested subscript type expressions such as `Borrow[list[int]]`.
- [x] Extend semantic annotation resolution for `Borrow[T]`, `MutableBorrow[T]`, `list[T]` and `set[T]` in this supported annotation path.
- [x] Ensure reading a borrow-typed parameter binding does not consume the reference binding in the current ownership pass.
- [x] Keep Cranelift rejection explicit for borrowed parameter types until a native borrowed-reference ABI exists.
- [x] Add semantic/type-property regression tests for nested shared and mutable borrow annotations.
- [ ] Implement source-level borrow creation and reference propagation through assignment and function calls; current annotation support alone is not borrowing semantics.
- [ ] Connect source-level loans to MIR `BorrowLocal`/`EndBorrow`, infer CFG regions and implement NLL.
- [ ] Implement borrow conflict checks over source-level owner and reference access, including owner escape validation.
- [ ] Implement drop flags, drop elaboration and native ownership ABI before claiming deterministic native destruction.

**Validation for this increment:** `cargo test -p hertz-semantic -p hertz-parser` passed after the parser and semantic changes. Full workspace validation is still required after the complete implementation sequence. O1–O9 remain partial/blocked; no complete-ownership or release-readiness claim is made.


### Ownership source-annotation validation — 2026-12-31

- [x] Add an explicit Cranelift negative test proving a source function with `Borrow[str]` is rejected before object emission while the borrowed-parameter ABI is absent.
- [x] Separate `needs_drop` from Copy/Move classification so `MutableBorrow[T]` remains non-Copy without incorrectly requiring destruction of the non-owning reference itself; aggregate drop properties recurse through tuple/union/optional members.
- [x] Final Linux workspace validation after the annotation and ABI-boundary tests: 151 tests passed, 0 failed; Clippy with `-D warnings`, formatting check, release workspace build, `scripts/validate.sh` and `git diff --check` passed.
- [ ] Windows validation for this increment remains pending; no Windows runner evidence was produced in this session.

**Current state:** source annotation parsing and type representation are implemented, but source-level borrow creation/propagation, NLL, owner escape checks, drop elaboration and generated native ownership ABI are not. Ownership architecture status remains **PARTIALLY IMPLEMENTED**, and v0.0.6 is not cleared for release by this increment.



### Reference identity and source borrow increment — 2026-12-31

- [x] Add a semantic `Expression::Borrow` node for Python-call-style `borrow(owner)` and `borrow_mut(owner)` expressions; no custom Hertz grammar operators were introduced.
- [x] Require explicit matching borrow expressions for `Borrow[T]` and `MutableBorrow[T]` local initializers; reject implicit owner-to-reference conversion.
- [x] Reject unknown owners, shared/mutable annotation mismatch and borrowed reference returns until escape analysis is available.
- [x] Reject borrowed function parameters at semantic lowering with an explicit HRT2102 blocker until caller-to-callee loan propagation is implemented.
- [x] Add MIR `CreateReference`, `CopyReference`, `MoveReference` and `ReferenceBinding` representations.
- [x] Add MIR reference-binding dataflow for initialization, shared-reference identity copy, mutable-reference transfer and use-after-move rejection.
- [x] Make Cranelift reject the new reference operations with an ownership-ABI diagnostic rather than compiling them as ordinary values.
- [ ] Connect semantic borrow expressions to MIR `CreateReference`, stable loan IDs, referent places and reference-binding metadata.
- [ ] Propagate loans through local assignments, calls, function parameters and supported returns.
- [ ] Implement backward reference liveness/NLL and CFG-aware escape analysis.
- [ ] Implement drop flags, drop elaboration and the native ownership ABI.

**Evidence:** semantic tests cover explicit construction rules, invalid implicit construction, capability mismatch, unknown owner, parameter blocker and borrowed-return rejection. MIR tests cover source reference creation at the MIR boundary, shared loan identity copy, mutable reference move invalidation and borrowed-parameter import rejection. Source borrow expressions still fail explicitly at MIR lowering with HRT3114; O1–O9 remain partial and the release is not cleared.

### Final source-reference/MIR binding increment — 2026-12-31

- [x] Add MIR `CreateReference` with destination local, referent place, borrow identity/kind, region and optional parent.
- [x] Route `CreateReference` through the independent MIR loan verifier and initialization analysis.
- [x] Add `ReferenceBinding` metadata, `CopyReference` and `MoveReference` operations, with validation of reference kind and referent type.
- [x] Add MIR reference-local dataflow and regressions for creation, shared identity copy, mutable move invalidation, and unsupported borrowed-parameter loan imports.
- [x] Add source semantic `borrow(owner)` / `borrow_mut(owner)` expression forms; enforce explicit matching initializer form and reject unknown owners, mismatches and borrowed return values.
- [x] Keep source borrow creation blocked at MIR lowering with HRT3114 until source-generated loan IDs/regions/binding metadata are properly propagated.
- [x] (Historical gate, superseded) Keep borrowed function parameters blocked with HRT2102 until interprocedural caller-to-callee loan import exists. The MIR-only import subset is now implemented; native ABI transfer remains blocked.
- [x] Keep Cranelift explicitly rejecting all loan/reference transfer operations pending native ownership ABI.
- [x] Final Linux validation for this increment: 155 tests passed, 0 failed; formatting, Clippy with warnings denied, release build, `scripts/validate.sh` and `git diff --check` passed.
- [ ] Windows validation pending.
- [ ] End-to-end source reference propagation, NLL, escape validation, drop elaboration and native ownership ABI remain unimplemented.

**Release decision:** ownership remains PARTIALLY IMPLEMENTED. The source parser and semantic checker can identify explicit borrow construction, but source references cannot yet flow through MIR to Cranelift. Do not release v0.0.6 on the basis of this partial implementation.


---

# Deferred ownership and borrowing task register — v0.0.7 roadmap

**Scope:** Preserve and continue the long-term ownership implementation from Hertz source semantics through verified MIR, deterministic destruction and Cranelift native execution. This advanced workstream is deferred from v0.0.6 to v0.0.7; it does not replace the focused HZ06-101–HZ06-120 v0.0.6 release checklist.

**Deferred implementation baseline (2026-12-31):** Type-level `Borrow[T]` / `MutableBorrow[T]` and explicit `borrow(owner)` / `borrow_mut(owner)` semantic expressions exist. MIR has loan records, explicit regions, `CreateReference`, `ReferenceBinding`, `CopyReference` and `MoveReference`, plus loan/reference dataflow verification. Typed local source borrow initializers now lower to MIR; unsupported standalone borrow expressions still report HRT3114. Borrowed function parameters are rejected (HRT2102); Cranelift rejects ownership instructions pending a native ABI. Linux validation for the current partial increment: 155 workspace tests passed, Clippy with warnings denied, formatting, release build, repository validation and diff check passed. These results validate the current subset only.

**Completion rule:** A task is complete only when its source-level behavior is connected through semantic IR and MIR, independently verified, and tested at the native boundary where applicable. Hand-authored MIR fixtures, type annotation parsing, Rust runtime unit tests or documentation alone do not satisfy end-to-end acceptance.

## Ownership milestones and dependencies

```text
OWN-A Type and semantic contracts
  -> OWN-B Source borrow lowering and provenance
  -> OWN-C Reference propagation and function ABI contracts
  -> OWN-D NLL and CFG lifetime analysis
  -> OWN-E Conflict, reborrow and escape analysis
  -> OWN-F Move paths and deterministic drop elaboration
  -> OWN-G Native ownership ABI and Cranelift integration
  -> OWN-H End-to-end, cross-platform and release qualification
```

OWN-A can proceed with OWN-B design. OWN-C depends on stable reference MIR representation. OWN-D and OWN-E depend on source-generated loans and propagation. OWN-F depends on definite initialization/move-path semantics. OWN-G depends on frozen value/reference/drop ABI contracts and drop elaboration. OWN-H depends on all required earlier milestones.

## OWN-A — Type and semantic ownership contracts

- [x] **HZ06-OWN-001 — Central ownership type properties.** Keep Copy/Move and needs-drop classification centralized in `hertz-types`; retain recursive aggregate rules and tests.
- [x] **HZ06-OWN-002 — Reference type variants.** Represent `Borrow[T]` and `MutableBorrow[T]` as distinct semantic types with shared-reference Copy and mutable-reference Move binding behavior.
- [x] **HZ06-OWN-003 — Python-style annotation parsing.** Parse nested reference annotations without adding non-Python grammar such as ampersand or custom borrow declarations.
- [x] **HZ06-OWN-004 — Explicit borrow expression model.** Represent `borrow(owner)` and `borrow_mut(owner)` in semantic IR and reject unknown owners and annotation/capability mismatch.
- [~] **HZ06-OWN-005 — Normative borrow semantics.** Specify owner mutability, shared and mutable access rules, reborrow rules, reference assignment/copy/move semantics, return/storage restrictions, and diagnostics. Existing checks are partial; the full contract is not yet implemented.
- [ ] **HZ06-OWN-006 — Source-span ownership diagnostics.** Preserve exact expression and binding spans for borrow creation, conflicting use, moved reference, escape and invalid reborrow diagnostics.

**OWN-A acceptance:** Positive and negative source tests prove the declared rules; diagnostics identify both the borrow origin and conflicting use where applicable. Parser acceptance alone is insufficient.

## OWN-B — Source borrow lowering and loan provenance

- [x] **HZ06-OWN-007 — Stable source loan IDs.** Allocate deterministic function-local `BorrowId` values during semantic-to-MIR lowering; guarantee uniqueness and stable mapping for each borrow origin.
- [~] **HZ06-OWN-008 — Owner-place resolution.** Resolve a borrow expression to a typed MIR `Place`, beginning with local bindings and then supported field/index projections. Reject unsupported or ambiguous places.
- [~] **HZ06-OWN-009 — Emit CreateReference.** Lower `borrow(owner)` / `borrow_mut(owner)` into `CreateReference` with the destination local, place, loan ID, capability, parent and provisional region.
- [x] **HZ06-OWN-010 — Populate ReferenceBinding metadata.** Generate binding-to-loan mappings from source programs rather than constructing metadata manually in tests.
- [~] **HZ06-OWN-011 — Reference-valued MIR reads.** `ReferenceRead` preserves reference kind/loan identity and `DereferenceReference` emits a typed referent read tied to that loan. Dereference currently accepts named locals only; full projection/reference-place operations and backend lowering remain pending.
- [~] **HZ06-OWN-012 — Remove HRT3114 for supported cases.** Replace the current blanket source-borrow lowering rejection with successful lowering for the explicitly supported local-borrow subset. Unsupported cases must retain precise diagnostics.

**OWN-B acceptance:** A Hertz source function that creates and reads a local shared reference lowers to verified MIR with the expected place and loan identity. Equivalent mutable-reference source also lowers. MIR dump/inspection tests assert provenance; negative source cases fail before codegen.

## OWN-C — Reference propagation and function contracts

- [~] **HZ06-OWN-013 — Shared-reference local assignment.** Lower shared reference assignment as an identity-preserving copy and ensure multiple bindings refer to the same active loan.
- [~] **HZ06-OWN-014 — Mutable-reference assignment.** Lower mutable reference assignment as a move; invalidate the source binding and reject every later source use.
- [~] **HZ06-OWN-015 — Reassignment and overwrite.** Added `UnbindReference` to kill one overwritten binding without ending its loan, then use BorrowId CFG liveness to end the loan only when no alias has a future use on any reachable path. Full call/return alias propagation and adversarial CFG qualification remain pending.
- [~] **HZ06-OWN-016 — Borrowed parameter import.** Borrowed parameters now receive synthetic external-root loan records and reference binding metadata in callee MIR. Calls can pass an existing reference local; a `BorrowUse` marker keeps the caller loan active through the call. Native ABI propagation remains pending; explicit `borrow(owner)` call arguments now lower to temporary BorrowLocal loans.
- [ ] **HZ06-OWN-017 — Call and return contracts.** Define which reference-return patterns are supported, encode lifetime relationships in function signatures/MIR, and reject unprovable caller/callee lifetime relationships. Do not allow arbitrary borrowed returns.

**OWN-C acceptance:** Compile-pass and compile-fail fixtures cover shared/mutable parameter passing, aliasing, move semantics, call nesting and return lifetime contracts. Callee verification must not invent a loan independent of the caller's owner.

## OWN-D — NLL and CFG lifetime analysis

- [~] **HZ06-OWN-018 — Reference use graph.** Added BorrowId use/def collection over MIR CFG blocks for reference reads, copies, moves and loan creation/end. Full reference-local/SSA use graph and call/return edge modelling remain pending.
- [~] **HZ06-OWN-019 — Backward reference liveness.** Added fixed-point backward BorrowId liveness over CFG successors, including loop back-edges and block joins. Reference-local SSA/call/return modelling and broader adversarial evidence remain pending.
- [~] **HZ06-OWN-020 — Region inference.** After NLL, infer a unique region end block from the final `EndBorrow` when all paths converge to one endpoint. Multi-endpoint path regions and owner-lifetime intersection remain pending.
- [~] **HZ06-OWN-021 — NLL EndBorrow placement.** Added path-conservative EndBorrow insertion using backward loan liveness and forward may-active loan state; branch paths with no future use can end at block entry. Full edge splitting, call/return liveness and loop adversarial qualification remain pending.
- [~] **HZ06-OWN-022 — Loop-carried references.** BorrowId liveness reaches a fixed point over loop back-edges and inserts endings on post-loop paths; per-iteration borrow creation, break/continue cleanup and loop-specific alias adversarial coverage remain pending.
- [~] **HZ06-OWN-023 — CFG join correctness.** Loan liveness and may-active state union predecessor facts across CFG joins; reference binding verifier retains MaybeBound on divergent paths. Full path-sensitive move/drop state and adversarial convergence evidence remain pending.
- [~] **HZ06-OWN-024 — Post-NLL verifier.** Existing borrow and reference-binding dataflow independently reject inactive-loan reads, use-after-end and stale binding provenance, including dereference. A dedicated post-NLL proof pass that checks final-use termination and owner accesses remains pending.

**OWN-D acceptance:** Tests demonstrate early loan termination after final use, branch-specific termination, loop-carried loans and rejection of use-after-end. Compare pre-NLL and post-NLL MIR in deterministic fixtures.

## OWN-E — Conflict checking, reborrowing and escape analysis

- [~] **HZ06-OWN-025 — Source-level conflict analysis.** Enforce shared/shared compatibility and reject shared/mutable or mutable/mutable overlapping loans from actual Hertz source.
- [~] **HZ06-OWN-026 — Owner access restrictions.** Reject owner mutation or move while an overlapping shared or mutable loan is active; permit access after the relevant loan ends.
- [ ] **HZ06-OWN-027 — Projection-aware overlap.** Connect field and index expressions to MIR places. Prove disjointness only for projections whose layout and index identity are known; treat unknown/dynamic projections conservatively.
- [~] **HZ06-OWN-028 — Reborrow creation.** Source lowering now creates shared reborrows from shared/mutable parents and mutable reborrows from mutable parents, preserving the parent BorrowId and referent place. Mutable reborrow from a shared parent is rejected. Projected reborrows and full path-sensitive source validation remain pending.
- [~] **HZ06-OWN-029 — Reborrow suspension/resumption.** MIR suspends mutable parents while a child loan is active and resumes after the final child ends; shared-to-shared reborrow is compatible. NLL now treats child creation as a parent-loan use. Nested branch/loop/early-exit qualification and adversarial cases remain pending.
- [~] **HZ06-OWN-030 — Escape and storage checking.** Semantic checking rejects borrowed returns, and MIR independently rejects borrowed function return signatures, borrowed call results and reference-valued return operands without a lifetime contract. Global storage/capture and aggregate escape analysis remain pending.
- [ ] **HZ06-OWN-031 — Lifetime diagnostic quality.** Report borrow origin, owner declaration, conflicting access and relevant control-flow path with stable diagnostic codes.

**OWN-E acceptance:** Source compile-fail tests cover all conflict classes, owner move/mutation, nested reborrows, branch/loop cases and escapes. Positive tests prove disjoint supported places and legal sequential borrows.

## OWN-F — Move paths, partial initialization and deterministic destruction

- [~] **HZ06-OWN-032 — Move-path model.** Added deterministic `MovePathId`/`MovePath`/`MovePathTree` structures and parent-child path construction. MIR `ReadPlace`, `MovePlace` and `StorePlace` now feed a separate CFG move-path dataflow pass; source field-place lowering and complete aggregate-layout semantics remain pending.
- [~] **HZ06-OWN-033 — Partial move checking.** MIR dataflow rejects reads of moved paths and whole-place reads after a partial move while preserving unaffected sibling paths. Source field/index expressions, nested aggregate layout validation and comprehensive CFG adversarial coverage remain pending.
- [~] **HZ06-OWN-034 — Drop requirements.** Type properties classify `needs_drop`; MIR validates explicit `DropLocal`/`DropPlace` only for droppable types and marks dropped move paths unavailable. Aggregate field destruction, user-defined destructor contracts and complete exactly-once semantics remain pending.
- [ ] **HZ06-OWN-035 — Drop flags.** Track initialized/moved subobjects and generate flags only where runtime control flow requires them.
- [~] **HZ06-OWN-036 — Drop elaboration pass.** Added forward definite-initialization analysis over the CFG and inserts reverse-declaration-order `DropLocal` operations at each normal return only for locals proven initialized on every path reaching that exit. Projected moves are conservatively excluded; runtime drop flags, partial aggregate cleanup and reassignment destruction remain pending.
- [~] **HZ06-OWN-037 — Exit-path cleanup.** Normal cleanup now covers multiple CFG return blocks, including early returns, while avoiding drops on paths where a local is not definitely initialized. Error/unwind cleanup, loop-sensitive dynamic flags and partial-field cleanup remain pending.
- [ ] **HZ06-OWN-038 — Reassignment cleanup.** Ensure overwritten owned values are destroyed exactly once, moved-from values are never destroyed twice, and partially initialized aggregates are cleaned safely.

**OWN-F acceptance:** Instrumented native tests prove exactly-once destruction on every supported path, including branches, loops, reassignment, partial initialization and early return. Static MIR tests verify drop flags and cleanup ordering.

## OWN-G — Native ownership ABI and Cranelift integration

- [~] **HZ06-OWN-039 — Freeze native value ABI.** Documented prototype ABI v1, opaque 64-bit generation-checked handles and ownership transfer semantics. Platform layout/alignment, FFI calling convention, reference representation and object-level version negotiation remain pending.
- [~] **HZ06-OWN-040 — Runtime ownership primitives.** Added safe Rust runtime value-handle operations for allocation, shared inspection, exclusive mutation, ownership transfer and exactly-once destruction, alongside existing string handles. Exported generated-code ABI symbols and Cranelift/linker integration remain pending.
- [ ] **HZ06-OWN-041 — Cranelift reference lowering.** Lower verified shared and mutable reference operations into the frozen ABI; remove blanket rejection only for fully supported operations.
- [ ] **HZ06-OWN-042 — Native function call ABI.** Pass borrowed parameters and return supported reference contracts safely across Hertz function boundaries.
- [ ] **HZ06-OWN-043 — Native drop glue.** Emit deterministic drop glue and cleanup blocks from drop-elaborated MIR; preserve correct behavior under early exits and errors.
- [ ] **HZ06-OWN-044 — ABI misuse rejection.** Reject invalid layouts, unsupported reference escape, invalid ownership transfer and mismatched ABI versions before object emission.
- [~] **HZ06-OWN-045 — Native memory safety tests.** Added runtime handle-table tests for stale handles, double-drop rejection, slot reuse, shared inspection, mutable access and ownership transfer. Native generated-code, sanitizer and error-path qualification remain pending.

**OWN-G acceptance:** Supported Hertz programs compile, link and execute without CPython or C-source fallback. The backend accepts only verified/elaborated MIR and has no unresolved ownership runtime symbols.

## OWN-H — End-to-end and release qualification

- [~] **HZ06-OWN-046 — Source compile-pass corpus.** Added and connected fixtures for shared/mutable borrow, shared reborrow, scalar copy and borrowed-parameter calls to an integration harness that runs semantic checking, MIR lowering and verification. The harness is authored but not yet executed; move fixtures and native destruction qualification remain pending.
- [~] **HZ06-OWN-047 — Source compile-fail corpus.** Added and connected fixtures for shared/mutable conflict, mutable reborrow from shared and borrowed-return escape with stable diagnostic-code assertions. The harness is authored but not yet executed; moved-reference, owner mutation/move and broader call-contract cases remain pending.
- [~] **HZ06-OWN-048 — MIR adversarial corpus.** Existing verifier tests cover duplicate/missing loan metadata, invalid region starts, loan conflicts, branch state and reference provenance; added projected move/reinitialization and drop checks. Dedicated invalid drop-flag cases and full loop/nested-reborrow adversarial coverage remain pending.
- [ ] **HZ06-OWN-049 — Platform qualification.** Run formatting, Clippy, full workspace tests, release build and native ownership tests on supported Linux and Windows runners. Record exact run identifiers and toolchain/target details.
- [~] **HZ06-OWN-050 — Ownership release audit.** Updated ownership architecture, testing guide, implementation status and source fixture documentation. Compatibility matrix, changelog/release notes and final qualification remain pending; HRT3114/HRT2102 are retained where features are unsupported.

**OWN-H acceptance:** Every supported ownership feature has source compile-pass, source compile-fail, MIR verifier and native behavior evidence. Linux and Windows evidence is recorded. The compatibility matrix and release notes match actual behavior.

## Required implementation order

| Milestone | Tasks | Exit condition |
|---|---|---|
| A — Semantic contract | OWN-005–006 | Normative rules and source diagnostics are precise |
| B — Source-to-MIR | OWN-007–012 | Local source borrows produce verified MIR |
| C — Propagation | OWN-013–017 | References safely flow through locals and supported calls |
| D — NLL | OWN-018–024 | Correct inferred loan ends across CFG paths |
| E — Safety | OWN-025–031 | Conflicts, reborrows and escapes are soundly checked |
| F — Destruction | OWN-032–038 | Move paths and exactly-once cleanup are verified |
| G — Native ABI | OWN-039–045 | Supported reference/drop operations execute natively |
| H — Release | OWN-046–050 | Full cross-platform evidence and accurate release contract |

## Definition of done for ownership

The advanced ownership workstream is complete only when all of the following are true:

1. A supported Hertz source borrow expression lowers to a real MIR loan with stable provenance; no manual metadata injection is needed.
2. Shared and mutable references propagate through every supported local and call boundary without losing identity or capability.
3. NLL and escape analysis are CFG-correct for the supported branches and loops.
4. The compiler rejects all invalid overlapping access, use-after-move, use-after-end and lifetime-escape cases in source programs.
5. Drop elaboration produces exactly-once destruction on every supported control-flow exit.
6. Cranelift and the runtime implement the same ownership ABI contract, and native programs demonstrate correct behavior.
7. The full positive/negative source corpus and malformed-MIR corpus pass on Linux and Windows.
8. Documentation and compatibility claims match the exact tested subset.

**Release policy:** Do not mark the ownership workstream complete or publish v0.0.6 with the ownership feature advertised while any mandatory task above is pending. If the release scope is intentionally narrowed, explicitly defer unsupported ownership capabilities and describe the reduced contract rather than claiming full ownership implementation.


### Conservative source loan conflict increment — 2026-12-31

- [x] Track source-created shared and mutable loans in the semantic ownership environment, including the owner and reference binding.
- [x] Reject overlapping incompatible shared/mutable borrow creation with HRT2210.
- [x] Reject moving a non-Copy owner while a shared loan is active (HRT2212), any direct owner read/access while mutably borrowed (HRT2213), and direct assignment while any loan is active (HRT2211).
- [x] Preserve shared loan aliases on reference copy and transfer mutable loan ownership to the destination binding on move.
- [x] Release loans when their reference binding's lexical scope is popped; branch joins retain loans from continuing paths and loops conservatively include loans created/transferred in the body.
- [~] This is intentionally conservative lexical analysis, not NLL. Same-scope last-use release, precise path-sensitive loan state, reborrowing, projected places and borrow-through-reference access remain open.
- [x] Add semantic regression cases for incompatible borrow creation, owner move/assignment restrictions and direct owner access under mutable borrow, including read-only builtin access; execution remains deferred to the test phase.

### Reference-local transfer increment — 2026-12-31

- [x] Lower initialization from an existing shared reference local to `CopyReference`, preserving the source loan ID.
- [x] Lower initialization from an existing mutable reference local to `MoveReference`, preserving the loan ID and expressing source invalidation in MIR dataflow.
- [x] Mark a mutable reference source binding moved in the semantic ownership pass when it is transferred into a new or existing binding; later reads are diagnosed by the existing moved-value rule.
- [x] Add semantic regression cases proving mutable-reference transfer invalidates the source while shared-reference copying leaves the source available (tests deferred).
- [x] Lower direct assignment from an existing reference local using the same shared-copy / mutable-move distinction.
- [x] Add source-to-MIR regression cases for shared and mutable reference aliases and provenance-carrying shared/mutable reference reads (tests are added but deliberately not run during the implementation phase).
- [x] Add `ReferenceRead` MIR operation carrying local, `BorrowId`, capability and type; verify the reference binding and active loan independently, and reject provenance-erasing `LoadLocal` reads of reference locals (HRT3054). Add malformed-MIR regression coverage for the erased-read case (test execution deferred).
- [x] Integrate explicit shared-copy and mutable-move reference transfers into MIR definite-initialization/move dataflow so destination initialization and mutable source invalidation are represented in both ownership and reference-binding analyses.
- [~] Codegen deliberately rejects `ReferenceRead` until the native ownership ABI is implemented; dereference/referent access remains unsupported.
- [~] Reference-valued reads now lower to `ReferenceRead` with loan ID and capability, and MIR dataflow checks the binding and active loan. Dereferencing/referent access, assignment overwrite/drop semantics and last-use lifetime handling remain open.
- [ ] Validate source-level rejection of use-after-move and all branch/loop aliasing cases after the implementation phase.

### Source-to-MIR local borrow increment — 2026-12-31

- [x] Allocate deterministic function-local `BorrowId` values for source borrow declarations.
- [x] Resolve named local owners to MIR `Place::local` for the supported local-only subset.
- [x] Emit `CreateReference` from typed `Borrow[T]` and `MutableBorrow[T]` local initializers.
- [x] Populate `Function.borrows` and `Function.reference_bindings` from source lowering.
- [x] Add source-to-MIR tests for shared and mutable local borrow declarations; MIR crate test result: 35 passed, 0 failed.
- [~] HRT3114 is removed for supported typed local declaration initializers only; standalone borrow expressions, projections, cross-block region inference and complete source reference use remain unsupported.
- [ ] NLL, call propagation, conflict/escape analysis, drop elaboration and native ownership ABI remain open.

**Safety boundary:** each currently emitted loan has a conservative single-block region. This is not NLL and does not establish native execution support.


### Reference reassignment and overwrite increment — 2026-12-31

- [x] Add source-level release of an overwritten reference binding without ending a shared loan that still has another tracked alias.
- [x] Track newly-created borrow expressions assigned to an existing reference local in semantic ownership analysis.
- [x] Lower `view = borrow(owner)` / `view = borrow_mut(owner)` into `CreateReference` for an existing typed reference local, with type/capability validation and stable loan metadata.
- [x] Emit `EndBorrow` before replacement when the overwritten local is the last statically known binding to the old loan.
- [x] Make MIR reference-binding dataflow invalidate bindings when their loan is explicitly ended.
- [x] Add semantic and MIR regression cases for replacing a reference, ending the replaced loan and then borrowing the previous owner mutably.
- [~] This is not full NLL: aliases and liveness across branches/loops are not yet path-sensitive, and the current static alias-count approximation must not be treated as a general lifetime proof.
- [ ] Compile and execute the new regression cases; tests remain deferred until implementation work is complete.


### CFG loan liveness and reference overwrite increment — 2026-12-31

- [x] Replace static alias-count-based `EndBorrow` emission with explicit `UnbindReference` for the overwritten binding.
- [x] Add MIR BorrowId use/def collection and a fixed-point backwards liveness analysis over CFG successors.
- [x] Add forward may-active loan dataflow; joins conservatively union loans that may be active on incoming paths.
- [x] Insert `EndBorrow` after a final use, immediately after an unused loan is created, or at a path-specific block entry when that path has no future use.
- [x] Keep shared aliases live through the same BorrowId; a future use of any alias keeps the underlying loan live.
- [x] Add source-level statement-granularity last-use release and regression cases for last-use release and a still-live shared alias.
- [x] Add a MIR regression case asserting `EndBorrow` immediately follows the final `ReferenceRead`.
- [~] Semantic last-use analysis is statement-granularity and conservatively over-approximates nested/shadowed names. MIR analysis is BorrowId-based and does not yet model complete SSA alias propagation across function call/return contracts or edge-split critical edges.
- [ ] Execute regression tests during the verification phase; no test suite has been run in this implementation pass.


### Move-path structure increment — 2026-12-31

- [x] Add stable `MovePathId`, `MovePath`, `InitState` and `MovePathTree` MIR data structures.
- [x] Build deterministic parent/child move-path nodes for each local root and every projected place prefix referenced by borrow/mutation MIR.
- [x] Add a structural regression test for nested projected-place parent/child relationships.
- [~] This is the structural foundation only. Type-layout validation, field-sensitive initialization/move transfer, partial moves, drop flags and destruction are not implemented by this increment.
- [ ] Run tests during the later verification phase; no test suite has been executed in this implementation pass.


### Provenance-checked dereference increment — 2026-12-31

- [x] Add typed semantic `deref(reference)` expression support for `Borrow[T]` and `MutableBorrow[T]`; reject non-reference operands.
- [x] Lower `deref(view)` to `DereferenceReference` carrying the reference local, BorrowId, capability and referent type.
- [x] Extend MIR static validation and borrow/reference-binding dataflow so dereference requires matching metadata and an active binding/loan.
- [x] Keep Cranelift rejection for `DereferenceReference` until the native ownership ABI is implemented.
- [x] Add source type-check and MIR lowering regression coverage.
- [~] Current lowering supports a named local reference only; projected references, nested dereference expressions, mutable referent mutation and native code generation remain pending.
- [ ] Run regression tests during the later verification phase; tests remain unexecuted in this implementation pass.


### Place-sensitive move dataflow increment — 2026-12-31

- [x] Add MIR `ReadPlace`, `MovePlace` and `StorePlace` operations with explicit projected `Place` values.
- [x] Include projected places in deterministic MovePathTree construction.
- [x] Add independent CFG move-path initialization dataflow: moving a path invalidates descendants, marks ancestors partially initialized and preserves sibling paths.
- [x] Whole-place reinitialization restores its known move-path descendants; projected reinitialization updates ancestor state conservatively.
- [x] Add regression coverage for moving one field, reading an unaffected sibling and rejecting a subsequent whole-aggregate read.
- [~] These operations are MIR-level only. Source attribute/index lowering, layout-aware field typing, partial aggregate construction, drop flags and native code generation remain pending.
- [ ] Tests remain authored but unexecuted until the implementation phase is complete.


### Reborrow provenance and parent lifetime increment — 2026-12-31

- [x] Allow `borrow(reference)` as a shared reborrow from a shared or mutable reference.
- [x] Allow `borrow_mut(reference)` only from an existing mutable reference; reject mutable reborrow from a shared reference.
- [x] Preserve the parent loan ID and original referent place in the child `BorrowRecord` and `CreateReference`.
- [x] Permit shared child loans from shared parents in MIR conflict verification; mutable parents are suspended while child loans are active.
- [x] Include parent-loan use at child creation in BorrowId liveness so NLL cannot end the parent before creating the child.
- [x] Add source type-check and MIR lowering regression cases for shared reborrow from a mutable parent.
- [~] Full nested reborrow graph analysis across branches/loops, early-exit cleanup, projected places and mutable referent operations remain pending.
- [ ] Tests remain unexecuted pending completion of the coding phase.


### Borrowed-return escape guard increment — 2026-12-31

- [x] Add MIR rejection for borrowed function return signatures without a supported lifetime contract.
- [x] Reject call results typed as borrowed references until caller/callee lifetime contracts exist.
- [x] Reject reference-valued return operands independently of semantic frontend diagnostics.
- [x] Add a malformed-MIR regression case for a borrowed return signature.
- [~] Global storage, closure capture, aggregate-contained references and cross-function lifetime relations remain pending.
- [ ] Tests remain unexecuted pending completion of coding.


### Initial deterministic drop elaboration increment — 2026-12-31

- [x] Add explicit MIR `DropLocal` and projected `DropPlace` operations.
- [x] Validate that drop instructions reference existing locals and only target types classified as `needs_drop`.
- [x] Track `DropLocal` as consuming the local in ownership dataflow; reject dropping a local that is not definitely initialized.
- [x] Add conservative drop elaboration for single-block functions with no moves: emit drops at normal return in reverse local declaration order.
- [x] Keep all drop operations unsupported by Cranelift until native drop glue/ABI is available.
- [~] Dynamic drop flags, conditional initialization, partial aggregate cleanup, reassignment cleanup and all multi-block exits remain pending.
- [ ] Tests remain authored but not run during the coding phase.


### Ownership source fixture corpus increment — 2026-12-31

- [x] Add source fixtures for shared borrow, mutable borrow, shared reborrow and scalar copy.
- [x] Add negative fixtures for shared/mutable conflict, mutable reborrow from shared and borrowed-return escape.
- [x] Document intended fixture categories and explicitly record that automated harness integration is pending.
- [~] Add moved-reference, owner mutation/move, call-contract and deterministic destruction fixtures; wire all fixtures to semantic/MIR harness with diagnostic assertions.


### Region endpoint and drop-path dataflow increment — 2026-12-31

- [x] Infer a unique `BorrowRegion.end` from the final NLL `EndBorrow` block when all paths share one endpoint.
- [x] Preserve conservative provisional region endpoints where branch-specific end blocks differ.
- [x] Feed `DropLocal` and `DropPlace` into move-path dataflow as path-consuming operations.
- [~] Full multi-endpoint region sets, owner-lifetime intersection and edge-sensitive cleanup remain pending.


### Borrowed parameter call-boundary increment — 2026-12-31

- [x] Enable `Borrow[T]` and `MutableBorrow[T]` function parameter annotations in semantic signatures.
- [x] Import borrowed parameter provenance into callee MIR using a synthetic external-root place, stable BorrowId and reference binding.
- [x] Allow a caller to pass an existing shared/mutable reference local to a matching borrowed parameter.
- [x] Emit `BorrowUse` after the call so caller-side NLL retains the loan across the call boundary.
- [x] Keep the native backend rejecting `BorrowUse` until the native reference ABI is implemented.
- [~] Nested call lifetime graph, callee owner mutation through mutable parameter and native ABI propagation remain pending.


### Direct borrow call-argument increment — 2026-12-31

- [x] Lower `borrow(owner)` and `borrow_mut(owner)` directly in supported call-argument positions to temporary `BorrowLocal` values.
- [x] Retain temporary call-argument loan IDs with `BorrowUse` markers after the call.
- [x] Preserve parent loan provenance when a direct call argument reborrows an existing reference parameter/local.
- [x] Add a source fixture and MIR regression case for `inspect(borrow(owner))`.
- [~] General nested call expressions, function argument lifetime relations and native ABI passing remain pending.


### Runtime ownership handle ABI increment — 2026-12-31

- [x] Add generic `HzValueHandle` with generation-checked slot reuse and stale-handle rejection.
- [x] Add `value_new`, `value_with`, `value_with_mut`, `value_take` and `value_drop`.
- [x] Keep owned `Value` non-Clone; shared/mutable access is closure-scoped under the handle-table mutex.
- [x] Add runtime regression tests for shared read, mutable list access, transfer, stale handles, double drop and slot reuse.
- [x] Document prototype ABI v1 and explicitly list missing FFI, target layout, error ABI, Cranelift and linker integration.
- [~] The current ABI is Rust-callable only; it is not yet an exported generated-code ABI.


### Implementation continuation — module graph foundation (2026-12-31)

- Added a source-module graph resolver in `crates/hertz-semantic/src/module_graph.rs`: ordered search roots, `.hz` and package initializer lookup, canonical path deduplication, top-level import extraction, dependency-first initialization order, and stable unresolved/parse/relative-import/cycle diagnostics (HRT2201–HRT2204).
- Added authored unit tests for dependency ordering, package initializers, missing imports and cycle detection. Tests remain unexecuted by instruction.
- Added `hz graph <entry.hz> [--search-root DIR]` for dependency graph inspection and resolver diagnostics.
- Added `docs/module-system.md` defining module identity and the current implementation boundary.
- Cross-module symbol checking, visibility, relative imports, semantic integration and native multi-object linking remain pending.


### Implementation continuation — class declaration model (2026-12-31)

- Added `hertz_semantic::classes::analyze_class_declarations` for nominal class names, typed fields, typed instance-method signatures, `self` typing, duplicate member checks and `__init__ -> None` validation.
- Added `hz classes FILE.hz` to inspect validated declarations and integrated class declaration/method-body validation into `check_source`/`hz check`. Raw semantic HIR lowering remains conservative because classes are not yet represented in HIR/MIR.
- Added class declaration tests and `docs/class-declarations.md`; tests remain unexecuted.
- Method-body field semantics, definite initialization, constructors, object allocation, dispatch and native object lowering remain pending.


### Implementation continuation — module export validation (2026-12-31)

- Module units now retain top-level export inventories for functions, classes and simple assigned names.
- `from module import name` validates exports and resolves `module.name` as a child module when the name is not exported. `from module import *` retains the module dependency without inventing a symbol list.
- Missing imported names now report HRT2205. Added authored tests for missing exports and child-submodule imports. Tests remain unexecuted.
- Imported names are not yet made available to semantic call-site checking; this increment does not complete cross-module compilation or linking.


### v0.0.6 module/class target synchronization — 2026-12-31

- [x] Add module export inventories and validate `from module import name`; resolve child submodules and report HRT2205 for missing exports/submodules.
- [x] Add `hz classes` and class declaration checking through `hz check`; authored semantic tests cover the declaration subset.
- [ ] Imported names are not yet injected into semantic scopes; cross-module call-site type checking and native multi-object linking remain pending.
- [ ] Class instances, field access/initialization, constructors, dispatch and native object layout/allocation/destruction remain pending.
- [ ] Keep HZ06-060 and HZ06-091 marked PARTIAL until their authored tests and version metadata respectively receive full release evidence; do not mark release gates complete from implementation-only checks.


### Nominal class annotation synchronization — 2026-12-31

- [x] Recognize declared nominal class types in field/method annotations and top-level function/local annotations, including forward references.
- [x] Reject unknown class annotation names.
- [ ] Class construction, field access/mutation, method dispatch and native object codegen remain pending.
