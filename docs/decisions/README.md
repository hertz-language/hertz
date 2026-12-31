# Architecture Decision Records

Use an Architecture Decision Record (ADR) for decisions that materially affect compiler architecture, crate boundaries, backend interfaces, runtime design, ABI, build/release engineering or long-lived engineering constraints.

## When an ADR is required

Create an ADR when a decision:

- selects or replaces a compiler/runtime architecture or backend;
- establishes a cross-crate interface, data model or ownership boundary;
- changes supported platforms, ABI guarantees or release engineering policy;
- resolves a consequential trade-off that future contributors must understand.

Routine implementation details do not require an ADR. Language grammar, static semantics, runtime behavior, standard-library APIs, package formats and compatibility guarantees must use the RFC process in `docs/rfcs/README.md`; an ADR may supplement an RFC for implementation architecture.

## Process

1. Copy `0000-template.md` to the next available `NNNN-short-title.md` file.
2. Use a monotonically increasing four-digit number; never reuse a number.
3. Set status to `Proposed` and discuss alternatives, constraints, consequences and rollback costs.
4. Review the proposal with maintainers before implementing an irreversible or cross-cutting choice.
5. After approval, set status to `Accepted`; record the implementation PR and date.
6. If replaced, retain the old ADR and set status to `Superseded by ADR-NNNN`.
7. Link relevant ADRs from `docs/10-decision-log.md` and update the task inventory when scope changes.

## Status values

`Proposed`, `Accepted`, `Rejected`, or `Superseded by ADR-NNNN`.

## Existing decisions

Historical architecture decisions remain in `docs/10-decision-log.md` and numbered architecture documents. New decisions should use this directory.
