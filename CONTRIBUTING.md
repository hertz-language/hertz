# Contributing to Hertz

Hertz is in research and specification. Contributions should prioritize correctness, Python interoperability, clear semantics and reproducible performance evidence.

## Before contributing
- Read the product vision and relevant language/runtime documents under docs/.
- Check the decision log for open or accepted decisions.
- Search existing issues before proposing duplicate work.

## Proposal requirements
A language or runtime proposal should describe:
1. Problem and motivation.
2. Example source code and expected behavior.
3. Alternatives considered.
4. Python compatibility impact.
5. Compiler/runtime implications.
6. Security and memory-safety implications.
7. Tests and acceptance criteria.

## Code contributions
- Keep changes focused.
- Add tests for behavior and failure paths.
- Do not claim package compatibility without a reproducible test.
- Do not claim performance improvements without benchmark methodology and results.
- Preserve Python behavior at interoperability boundaries.
- Document any supported-platform or ABI limitations.

## Current status
The repository contains an early interpreter prototype and research documentation. Compiler/runtime implementation has not yet been established. Contributions should not assume the proposed architecture is already implemented.
