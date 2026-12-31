# Ownership Testing

## Current MIR verifier suite

Run:

```bash
cargo test -p hertz-mir
```

The MIR tests validate loan identity metadata, shared/shared compatibility, shared/mutable conflict rejection, multiple mutable-loan rejection, mutation/move conflicts, explicit loan termination, conservative place overlap, wrong region starts, simple shared reborrowing from a mutable parent, and a loan remaining active after a CFG join when only one predecessor ends it.

## Required compiler tests

The frontend must provide source-level compile-pass and compile-fail fixtures for Borrow[T], MutableBorrow[T], owner escape, NLL, reborrowing, branch joins, loops and field-sensitive ownership. The current source-to-MIR slice covers only typed local initializers that borrow a named local owner; it supports direct reference-local copy/move transfers and provenance-carrying reference reads, but not dereferencing/referent access, borrowed function parameters, projections or native execution.

## Required MIR tests

Add tests for branch-merged loans, loop-carried loans, parent-child reborrow suspension/resumption, invalid region ordering, missing loan metadata, duplicate loan IDs, move-path states, drop-flag propagation, cleanup insertion and post-elaboration verification.

## Required native tests

Native tests must verify ownership transfer, borrowed parameter representation, return ownership, one-time destruction, reassignment cleanup, partial destruction and early/error-path cleanup. These cannot pass until the internal native ownership ABI and drop elaboration are implemented.

## Safety tools

Use Miri for Rust implementation-level unsafe code where applicable, AddressSanitizer on supported native builds, and Valgrind where available. These tools supplement, and do not replace, Hertz compiler acceptance/rejection and native behavior tests.

## Source annotation coverage — 2026-12-31

- Parser/semantic regression: nested Python-style `Borrow[list[int]]` and `MutableBorrow[list[int]]` parameter annotations parse and lower to distinct type variants.
- Type-property regression: shared references are Copy as reference bindings; mutable references are Move; neither reference binding itself requires drop.
- Native boundary: borrowed parameter types remain explicitly unsupported by Cranelift and require a dedicated native ABI integration test before support can be claimed.


## Source-level borrow expression boundary

The semantic frontend recognizes `borrow(owner)` and `borrow_mut(owner)` as explicit source-level reference constructors. The MIR lowerer emits `CreateReference` for a typed local initializer with a named local owner, matching referent type and capability. Tests should additionally cover source-generated owner conflicts, dereference/referent access, NLL, reborrowing, escapes and calls; these remain implementation work beyond the newly added provenance-carrying `ReferenceRead` subset. Direct local transfer tests cover shared-copy and mutable-move lowering, with semantic moved-source diagnostics; a source fixture also checks that a reference read lowers to `ReferenceRead` with its loan identity. Standalone borrow expressions outside supported initializers remain rejected with HRT3114.


## Source-to-MIR local borrow coverage — 2026-12-31

The MIR lowering suite now contains source-level cases for shared and mutable local borrow initializers. These verify deterministic loan IDs, whole-local place origin, borrow capability and binding metadata. The native backend continues to reject ownership MIR until the ownership-aware ABI is implemented.


The semantic ownership test corpus now includes regression cases for incompatible shared/mutable borrows, moving or assigning an owner while borrowed, and shared-copy versus mutable-move reference binding behavior. These tests are added but remain unexecuted until the implementation phase is complete. The current conflict pass uses conservative lexical loan lifetimes and must not be described as NLL.


MIR reference-read verification now checks that the read's local binding carries the declared loan and that the loan is active. The source-to-MIR test for a shared reference passed to a supported builtin is added but has not yet been executed.


## Drop elaboration subset

MIR regression coverage has been authored for a simple owned local being
dropped after its initialization and for explicit drop validation. The current
elaborator is intentionally restricted to single-block functions without any
move operation. It does not qualify conditional initialization, multi-block
control flow, partial moves, reassignment, error exits or native destruction.
The regression suite has not yet been executed.

## Source fixture corpus

`tests/ownership/pass/` and `tests/ownership/fail/` now contain initial Hertz source fixtures for supported local borrow/reborrow/scalar-copy behavior and rejected conflicting/escaping cases. `tests/ownership/README.md` records the intended categories and current harness limitation. These files have not been executed; they are not yet release qualification evidence.


Borrowed parameter coverage now includes a source fixture where a caller
creates a local shared reference and passes it to a function accepting
`Borrow[int]`. The callee imports a synthetic external-root loan. This fixture
is authored but has not been run; it does not qualify native call ABI support.


A direct `inspect(borrow(owner))` source fixture and MIR regression case have
been added. They exercise temporary loan creation and the post-call `BorrowUse`
marker. They remain unexecuted until the final test phase.


The runtime handle table has authored tests for shared inspection, exclusive
mutation, ownership transfer, stale handles, double-drop rejection and slot
reuse. These tests have not yet been executed in the implementation phase.
They do not substitute for generated native-code or sanitizer qualification.
