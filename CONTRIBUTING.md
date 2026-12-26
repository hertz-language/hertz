# Contributing to Hertz

Hertz is an experimental language specification and prototype. Contributions should prioritize precise semantics, independent-runtime constraints, static diagnostics, memory safety and reproducible evidence.

## Before contributing

- Read the product vision and relevant documents under docs/.
- Check the decision log for accepted constraints and open decisions.
- Search existing issues before proposing duplicate work.

## Proposal requirements

Describe the problem, motivation, examples, expected behavior, alternatives, Python compatibility impact, compiler/runtime implications, security and memory-safety implications, and testable acceptance criteria.

## Code contributions

- Keep changes focused and add tests for success and failure paths.
- Do not claim package compatibility without reproducible evidence.
- Do not claim performance improvements without benchmark methodology and results.
- Never introduce a CPython runtime dependency or fallback.
- Do not load CPython extension modules as Hertz native extensions.
- Document platform and ABI limitations.

## Current status

The repository contains research documents and an early historical interpreter prototype plus a Rust status CLI scaffold. A production compiler/runtime has not been implemented.
