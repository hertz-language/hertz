# 09 — Roadmap

## Stage 0 — Specification and project infrastructure

- [x] Define independent runtime and no-CPython constraint.
- [x] Document the typed .py subset direction and native .hz frontend.
- [x] Establish three repositories and initial CI scaffolds.
- [ ] Finalize license, governance and contribution policy.

## Stage 1 — Language foundation

- [ ] Freeze a minimal .hz grammar and source compatibility rules.
- [ ] Implement lexer, parser, AST and diagnostics.
- [ ] Implement name resolution and module graph.
- [ ] Specify primitive types, functions, structs, enums and control flow.
- [-] Implement static type checker: type algebra and typed HIR checker prototypes exist; AST lowering and full conformance remain pending.

## Stage 2 — Typed IR and native backend

- [-] Define verified backend-neutral typed IR: initial semantic IR exists; verifier, source-AST lowering and MIR remain pending.
- [-] Compare LLVM and Cranelift: Cranelift object-code prototype exists; reproducible benchmark and cross-platform evaluation remain pending.
- [-] Implement first native backend: Cranelift emits restricted integer/bool object code; complete lowering, linking, runtime ABI and debug metadata remain pending.
- [ ] Produce a standalone native executable without CPython installed.

## Stage 3 — Independent runtime

- [ ] Specify value representation, ownership and memory management.
- [ ] Implement strings, numbers, collections, errors and modules.
- [ ] Implement I/O and process lifecycle.
- [ ] Add concurrency and async model after core semantics stabilize.

## Stage 4 — Python subset frontend and migration

- [ ] Publish supported Python syntax/semantics matrix.
- [ ] Translate typed Python subset into shared IR.
- [ ] Diagnose unsupported dynamic constructs without runtime fallback.
- [ ] Implement HME dependency graph and CPython-coupling analysis.
- [ ] Produce migration reports and fixture-based tests.

## Stage 5 — Native Extension ABI and ecosystem

- [ ] Specify stable C-compatible ABI, ownership and error rules.
- [ ] Build a native library binding example with no CPython dependency.
- [ ] Implement package metadata and platform compatibility checks.
- [ ] Add conformance, fuzzing and reproducible benchmark suites.

## Release gates

A feature is released only after implementation, tests, documentation, security review where applicable, and platform evidence exist. A proposal or scaffold is not a completed capability.
