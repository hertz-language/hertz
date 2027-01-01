# Optimization levels and correctness policy

**Status:** Policy for a future optimization pipeline. The current Hertz compiler does not expose user-selectable Hertz optimization levels or a Hertz-owned MIR optimization pass manager.

## Levels

- **O0 — diagnostic/debug:** preserve source structure where possible, prioritize predictable diagnostics and low compile latency. No semantics-changing transformations.
- **O1 — basic:** local constant folding, copy propagation and unreachable-code cleanup only after each pass has verifier and differential tests.
- **O2 — standard:** add interprocedural optimization and inlining only with explicit cost limits, recursion handling and code-size controls.
- **O3 — aggressive:** optional specialization, loop transformations and target-specific optimization; enabled only where benchmarks show a benefit and correctness evidence is available.

These names are proposed policy, not currently accepted CLI flags. Cranelift backend settings remain an implementation detail until a stable Hertz option contract is accepted.

## Correctness guarantees

- Optimization must preserve all documented Hertz observable behavior, including integer overflow, evaluation order, exceptions, I/O ordering and resource lifetime when those features exist.
- No transformation may rely on Python behavior that Hertz does not implement.
- Every pass must declare preconditions, invariants, analyses consumed and invalidated, and failure behavior.
- The verifier must run at defined pass boundaries; invalid IR must not reach code generation.
- Each pass requires unit tests, negative tests and differential comparison against an unoptimized execution path or a trusted semantic evaluator.
- Undefined behavior or unsupported constructs must not be optimized into apparently valid programs.

## Measurement and rollout

New passes begin disabled. Enable them by default only after correctness tests pass, compile-time impact is measured, representative workloads show a repeatable benefit, and generated code size is reviewed. Use the methodology in `docs/33-benchmark-methodology.md`.
