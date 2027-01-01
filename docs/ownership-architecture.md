# Hertz Ownership Architecture

**Implementation status: partial MIR foundation; not a complete borrow checker.**

This document describes the implemented subset and its enforced boundaries. It does not claim Rust-equivalent ownership or native destruction.

## Design constraints

Hertz source remains Python-grammar compatible and statically typed. Rust is the compiler implementation language and Cranelift is the native backend. Ownership must be enforced statically; runtime reference counting is not a substitute.

The type algebra and parser recognize `Borrow[T]` and `MutableBorrow[T]`, and the semantic IR has an explicit borrow-expression node used by `borrow(owner)` and `borrow_mut(owner)`. A reference annotation cannot be initialized by an implicit owner-to-reference conversion; the initializer must be an explicit matching borrow expression. Unknown owners, mismatched shared/mutable forms and borrowed returns are rejected. Borrowed function parameters are now accepted for the MIR-only call-boundary subset; native ABI transfer and general lifetime contracts remain pending. Borrowed returns are rejected in semantic checking and independently in MIR, including borrowed return signatures and borrowed call results without an explicit lifetime contract. The current source-to-MIR slice lowers a named local owner in a typed `Let` initializer to `CreateReference`, with a deterministic function-local `BorrowId`, a whole-local `Place`, a provisional single-block region and a `ReferenceBinding`. It also lowers direct reference-local initialization and assignment from another reference local: shared references use `CopyReference`, mutable references use `MoveReference`, and the semantic ownership pass invalidates a moved mutable-reference source. A reference-valued local read now emits `ReferenceRead` with its binding's loan ID and capability; the MIR verifier checks that the binding and loan are active. The typed `deref(reference)` operation emits a `DereferenceReference` with the referent type and the same loan provenance. Named-local dereference is checked against active loan and binding dataflow; projected referent access, mutable referent writes and general reference operations remain unsupported.

## Copy and move

`hertz-types::Type::properties()` is the centralized classification used by semantic ownership and MIR lowering. Scalars and recursively Copy tuples are Copy. Strings, bytes, collections, named objects, `object` and `Any` are non-Copy. Named user types are conservatively non-Copy.

A non-Copy read lowered as a consuming expression uses `LocalAccess::Move`; selected non-consuming operations use `LocalAccess::SharedBorrow` as access intent only. That access intent is not itself a loan.

## MIR loan representation

The MIR now defines:
- `BorrowId`: a deterministic function-local loan identity.
- `BorrowKind::{Shared, Mutable}`.
- `Place`: a local plus projections.
- `Projection::{Field, ConstantIndex, DynamicIndex, Dereference}`.
- `BorrowRegion`: explicit start and end basic blocks.
- `BorrowRecord`: loan identity, place, capability, region and optional parent.
- `BorrowLocal`, `CreateReference`, `EndBorrow`, `CopyReference`, `MoveReference` and `MutatePlace` instructions.
- `ReferenceBinding` metadata maps reference locals to loan identities and borrow capabilities.

The MIR verifier validates loan metadata, unique identities, parent references, borrow creation, overlapping-place conflicts, explicit ending, mutation while borrowed and moving while borrowed. It uses conservative overlap: distinct locals and statically distinct fields/constant indices are disjoint; whole-place and dynamic/unknown projections overlap conservatively.

The current region model uses explicit MIR endpoints. BorrowLocal/CreateReference must occur in its declared start block, and the declared end block must be reachable from the start. It is not NLL. The frontend emits `CreateReference` for the limited local initializer subset described above. The reference-binding verifier checks explicit copy/move transfer instructions and provenance-carrying `ReferenceRead` operations. The source lowerer emits these for direct reference-local initialization, assignment and supported reference-valued reads. Overwrite/release semantics and dereference operations remain open. Reborrow parent suspension is represented in the verifier foundation. At CFG joins, a parent is considered suspended only if it is suspended on every incoming path; this conservatively preserves access conflicts on paths where the parent is not suspended. Full parent/child region and branch-sensitive reborrow semantics remain incomplete.

## Initialization and moves

The existing MIR pass tracks uninitialized, initialized, moved and maybe-initialized local states through CFG edges. It rejects reads that are not definitely initialized. An additional MovePathTree dataflow pass handles projected `ReadPlace`, `MovePlace` and `StorePlace`: a partial move invalidates the selected path and descendants, marks ancestors maybe-initialized and preserves siblings. Source field/index lowering and complete aggregate layout typing remain pending.

## Backend boundary

Cranelift codegen explicitly rejects all ownership loan, reference dereference, and projected-place read/move/store instructions with an unsupported-ABI error. It must not interpret loans as ordinary local loads. The runtime contains an internal Rust `Value` prototype and a generation-checked string handle API, but generated Hertz code does not yet use an end-to-end ownership-aware native ABI.

## Destruction

Drop flags, drop elaboration and generated cleanup on return/break/continue/error paths are not implemented. `TypeProperties::needs_drop` is a classification property only; it does not prove emitted destruction. Runtime `Value` Rust destruction applies inside the Rust runtime and is not equivalent to compiler-generated Hertz drop glue.

## Supported subset and blockers

| Capability | Status |
|---|---|
| Central Copy/Move properties | Implemented |
| Local move and reinitialization checking | Implemented in current semantic/MIR subset |
| CFG initialization/move analysis | Implemented for local slots; more path-sensitive coverage needed |
| MIR loan identities | Implemented |
| Shared/shared compatibility | Implemented in MIR verifier |
| Explicit region start/end validation | Implemented for modeled MIR endpoints |
| Parent/child shared reborrow foundation | Implemented for a simple same-block case; broader region semantics remain incomplete |
| Shared/mutable and mutable/mutable conflicts | Implemented for modeled MIR places |
| Move/mutation while loan active | Implemented for modeled MIR operations |
| Conservative place overlap | Implemented model; source fields are not yet lowered |
| Borrow[T] / MutableBorrow[T] annotation and local borrow initializer | Partial: source-to-MIR CreateReference, direct local copy/move transfer and provenance-carrying reads work for named local owners; dereference/use/reborrow remain blocked |
| Reference binding identity and transfer | Partial: MIR binding metadata, shared-copy/mutable-move instructions, provenance-carrying reference reads and local dataflow verifier; overwrite cleanup and call propagation blocked |
| Complete reborrowing | Partial model only |
| NLL / inferred lifetimes | Blocked: backward reference liveness and region constraints |
| Borrow escape checking | Blocked: return/storage reference representation |
| Field-sensitive partial moves | Blocked: class/member/tuple places and move paths |
| Drop flags and drop elaboration | Not implemented |
| Native ownership ABI / destruction | Not integrated; loan instructions rejected by codegen |
| Native borrow/destruction execution tests | Blocked by codegen/runtime ABI |

## Required next steps

1. Extend source lowering from provenance-carrying reference reads and local transfers to safe dereference/referent access and complete overwrite semantics.
2. Implement reference propagation through function call argument/parameter boundaries; borrowed parameters currently fail with an actionable diagnostic.
3. Compute backward liveness for reference values and insert `EndBorrow` at verified NLL points.
4. Validate owner lifetime, borrowed returns, escape and reborrowing over CFG joins and loops.
5. Add place projections only after class/tuple layout metadata can identify fields safely.
6. Add initialization move paths and drop flags, then a verified drop-elaboration pass.
7. Define and test the native value ABI before emitting ownership operations in Cranelift.

Do not mark ownership complete until compile-pass, compile-fail, MIR and native execution tests cover the supported contract.

## Source annotation increment — 2026-12-31

The parser and semantic type algebra now recognize Python-style `Borrow[T]` and `MutableBorrow[T]` annotations, including nested supported generic forms such as `Borrow[list[int]]`. `Borrow[T]` is represented as a non-owning shared-reference type and is classified as Copy at the reference-binding level; `MutableBorrow[T]` is non-Copy. Neither reference type requires destruction of the reference itself. The semantic ownership pass does not consume a borrow-typed parameter merely because its binding is read.

This is annotation/type representation support only. It does **not** establish that source-level borrow creation, reference propagation through calls/assignments, conflict checking, NLL, owner lifetime validation, or native borrowed-parameter passing is implemented. The Cranelift ABI explicitly rejects these reference types until the ABI contract and lowering are implemented. Do not use this annotation support as evidence that arbitrary borrowing programs are safe or executable.


## Source-to-MIR local borrow implementation — 2026-12-31

The semantic-to-MIR lowerer now handles `let view: Borrow[T] = borrow(owner)` and `let view: MutableBorrow[T] = borrow_mut(owner)` when `owner` resolves to a previously declared local and the annotation exactly matches the owner's type and requested capability. It emits `CreateReference`, records a deterministic loan identity, and populates `Function.borrows` and `Function.reference_bindings`. The provisional region is the creation block only; this is a temporary conservative boundary, not inferred lifetime analysis. Direct reference-local copy/move, assignment and provenance-carrying `ReferenceRead` are implemented in the current subset. Dereference/referent access, overwrite cleanup, function parameters, source reborrows, projections, NLL and native code generation remain unsupported.


### Conservative source-level loan checks

The semantic ownership pass now tracks source-created loans by owner and reference binding. It rejects incompatible shared/mutable loan creation, direct owner assignment while any loan is active, moving a non-Copy owner under a shared loan, and direct owner access under a mutable loan. Shared copies add an alias binding; mutable moves transfer the tracked reference binding. Scope exit releases loans tied to bindings declared in that scope. These checks are conservative lexical checks, not NLL; they do not yet model last-use release, field projections, dereference access, reborrows, or full branch-sensitive loan states.


### Provenance-carrying reference reads

A source read of a known local `Borrow[T]` or `MutableBorrow[T]` binding now lowers to MIR `ReferenceRead`, which records the source local, exact `BorrowId`, capability and reference type. The verifier checks both that the local is bound to that loan and that the loan is active at the read. This is not dereference support: it preserves the reference value's identity through MIR and keeps native codegen rejected until the ownership ABI exists.

## Reference reassignment (incremental implementation)

A typed reference local may be reassigned from another reference local or from
`borrow(owner)` / `borrow_mut(owner)`. Shared reference transfer is represented
as `CopyReference`; mutable reference transfer is represented as
`MoveReference`. When a destination is overwritten, the lowering currently
emits `EndBorrow` only when its static binding metadata indicates that it is
the final known alias for the old loan. The semantic checker similarly releases
the old binding's loan and records a newly assigned borrow.

This is an interim lexical/static-alias rule, not non-lexical lifetime
inference. Alias counts are not yet path-sensitive across branches and loops,
and the compiler still rejects native execution of ownership MIR until the
runtime ABI and Cranelift lowering are implemented.


## CFG loan liveness and reference overwrite

Reference overwrite is represented explicitly by `UnbindReference { local,
borrow }`. This invalidates the overwritten binding but does not directly end
the underlying loan, because another shared alias may still be live. A MIR
BorrowId liveness pass computes block USE/DEF sets, iterates backward to a
fixed point across CFG successors, and combines that with forward may-active
loan propagation. Predecessor facts are unioned conservatively. `EndBorrow` is
inserted only where a loan has no future use on that path.

The semantic checker also releases reference loans after their last future
statement-level use. This is an early source diagnostic improvement, not the
authoritative NLL proof: nested binding identity, complex shadowing, full
reference-valued SSA propagation, function call/return contracts and critical
edge splitting remain incomplete. The MIR pass is the primary CFG-level
mechanism, but it must still be qualified with branch/loop adversarial tests.


## Move-path structure (foundation only)

MIR now exposes `MovePathId`, `MovePath`, `InitState` and `MovePathTree`. The
tree is derived deterministically from local roots and projected places already
represented in borrow/mutation MIR. Every projection prefix becomes a node,
with parent/child links. This does not yet enable field-sensitive moves: the
source semantic IR still lacks the required field/index place lowering, and
initialization transfer, partial-move checks, drop flags and drop elaboration
remain pending.


## Provenance-checked dereference (initial subset)

The typed source builtin `deref(reference)` accepts `Borrow[T]` and
`MutableBorrow[T]` and has result type `T`. For a named reference local, MIR
emits `DereferenceReference` with the local, BorrowId, capability and referent
type. The verifier checks static type/provenance metadata and independently
checks that the loan and binding are active at the dereference. Dereference is
part of BorrowId liveness. Cranelift intentionally rejects it until the native
ownership ABI is available. This initial subset does not yet support projected
reference places, mutable referent writes, or arbitrary dereference expressions.


## Place-sensitive move paths (initial MIR subset)

MIR now defines `ReadPlace`, `MovePlace` and `StorePlace` operations. Their
projected places contribute prefixes to `MovePathTree`, and an independent CFG
dataflow pass tracks `InitState` per path. Moving a field marks that path and
its descendants moved, while ancestors become partially initialized and
sibling paths remain available. Whole-place reads after a partial move are
rejected. Reinitializing a whole place restores its known descendants; a
projected write conservatively updates ancestor state. These operations are
not yet emitted from Hertz source because field/index expression lowering and
layout-aware typing are still missing. They remain unsupported by Cranelift.


## Reborrow provenance (initial subset)

A source `borrow(reference)` now creates a shared child loan from either a
shared or mutable reference. `borrow_mut(reference)` requires a mutable parent.
The child retains the parent's BorrowId and the original referent place. MIR
permits shared-to-shared reborrows, suspends mutable parents while children
are active, and resumes a parent after its final active child ends. The NLL
use graph treats child creation as a use of the parent loan, preventing the
parent from ending before the child is created. Full nested CFG, early-exit and
projected-place qualification remains incomplete.


## Initial deterministic drop elaboration

MIR defines explicit `DropLocal` and `DropPlace` operations. The verifier
rejects drops of non-dropping or unknown locals and rejects a `DropLocal` when
its local is not definitely initialized. A conservative first elaboration pass
inserts reverse-declaration-order local drops at normal return for single-block
functions that contain no moves. This deliberately avoids claiming safety for
conditional initialization, partial moves, reassignment or multi-block CFGs.
Those cases require per-path drop flags and cleanup elaboration. Cranelift
continues to reject drop operations until native drop glue and its ABI exist.


## Region endpoint refinement and drop-path state

After NLL insertion, the lowerer refines a borrow's provisional `region.end`
when every path converges on one unique final `EndBorrow` block. If a loan has
multiple path-specific end blocks, the single-endpoint region representation
remains conservative; a set/edge-based region representation is still needed.
`DropLocal` and `DropPlace` also consume their corresponding move paths in
the MIR initialization analysis, preventing later projected reads from being
accepted after destruction.


## Borrowed parameter call boundary (MIR-only subset)

`Borrow[T]` and `MutableBorrow[T]` parameters are now accepted by the semantic
signature checker. The callee lowerer imports each borrowed parameter as a
function-local loan rooted at an explicit dereference projection of the
parameter slot, with a corresponding reference binding. Calls may pass an
existing reference local to a matching parameter. A `BorrowUse` marker after
the call keeps the caller loan live through the call in the NLL use graph.
This is a verified MIR call-boundary contract, not yet a native ABI: Cranelift
continues to reject the reference operations. Direct borrow expressions as
call arguments and native reference transfer remain unsupported.


Direct `borrow(owner)` and `borrow_mut(owner)` expressions are also lowered in
supported call-argument positions as temporary loans retained by `BorrowUse`
markers after the call. Native reference transfer remains unsupported.


## Runtime handle ABI prototype v1

The runtime now exposes generic generation-checked `HzValueHandle` operations
for allocation, shared inspection, exclusive mutation, ownership transfer and
destruction, in addition to the existing string-handle table. Values remain
non-Clone; handles encode a slot and generation, and stale/double-drop access
is rejected. See `docs/ownership-abi.md` for the exact prototype contract and
its limitations. This is currently a safe Rust API, not an exported C ABI or
a Cranelift-integrated generated-code ABI.
