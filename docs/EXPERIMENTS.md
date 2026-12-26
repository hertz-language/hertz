# Experiments

All experiments are proposals until a reproducible implementation and result are committed.

## A — Minimal native Hertz executable

Goal: produce a standalone native executable that runs in an environment without CPython installed.

Measure build reproducibility, startup, binary dependencies, target support and generated artifact size. Verify linked libraries and runtime dependency metadata; do not rely only on successful local execution.

## B — LLVM versus Cranelift backend spike

Implement equivalent minimal control flow and integer operations. Compare compiler implementation effort, compile time, output correctness, runtime performance, binary size, debug support and target coverage. Do not select a backend based on a single benchmark.

## C — Typed Python subset frontend

Define a small fixture corpus and lower supported constructs into the same typed IR as .hz. Unsupported dynamic features must produce diagnostics. The experiment must not execute CPython or use a Python interpreter fallback.

## D — Native Extension ABI

Bind a small CPython-independent C library. Test ABI negotiation, ownership, errors, callbacks, threading and allocator boundaries. Do not use CPython extension modules as Hertz plugins.

## E — Hertz Migration Engine

Analyze dependency manifests and source without executing project code by default. Detect dynamic imports, eval/exec, reflection, monkey-patching, CPython C API use, extension modules and native libraries. Emit evidence-backed JSON and Markdown reports.
