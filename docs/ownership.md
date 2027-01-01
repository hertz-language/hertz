# **Hertz Ownership Architecture — Detailed Implementation Specification**

> **Status note:** This is the target architecture and implementation specification. It describes required future behavior as well as current design decisions; it is not evidence that every listed capability is implemented. Current implementation status is tracked in `task.md` and `docs/ownership-architecture.md`.
>
> **Implementation snapshot — 2026-12-31:** The ownership register contains 50 tasks: 6 complete, 33 partial and 11 pending (45% task-weighted implementation progress). The latest increments add explicit reference unbinding, BorrowId-based fixed-point CFG liveness, forward may-active loan propagation, path-conservative `EndBorrow` insertion a structural parent/child MovePath tree, provenance-checked `deref(reference)` for named local references, MIR-level projected-place move dataflow, source reborrow provenance with mutable-parent suspension, and MIR escape guards for borrowed returns, CFG-aware definite-initialization drop elaboration, a MIR-only borrowed-parameter call boundary, and a Rust runtime handle ABI prototype. Semantic last-use release is statement-granularity. `cargo check --workspace`, formatting check and `git diff --check` pass. The test suite has intentionally not been run in this implementation pass. Borrowed function parameter MIR import is now supported for existing reference-local arguments; direct borrow-at-call and native ABI propagation remain incomplete. Full region inference, projection-aware source access, dynamic drop flags, partial-field cleanup and error/unwind cleanup and the exported generated-code ABI, Cranelift ownership lowering and native ownership qualification also remain incomplete. Do not interpret this snapshot as ownership completion.

## **1. Architectural decision**

Hertz should implement a **statically checked, ownership-based memory model inspired by Rust**, with a hybrid runtime allocation strategy.

The important distinction is:

- **Ownership and borrowing are compiler-enforced language semantics.**
- **Allocation and deallocation are runtime implementation details.**
- **MIR carries ownership information through lowering and optimization.**
- **The native backend must preserve ownership and cleanup semantics.**

Do not implement ownership as a runtime reference-counting system alone. Runtime reference counting cannot reliably prevent use-after-move, conflicting mutable access, or invalid reference lifetimes. These must be rejected by the compiler.

**Recommended Hertz ownership model**

**Compile-time ownership system**

Move · Copy · Shared Borrow · Mutable Borrow · Lifetimes · Drop checking

**Ownership-aware MIR**

Move paths · Borrow regions · Initialization state · Drop flags · Cleanup paths

**Stack / registers**

Scalars, small Copy values

**Heap / arenas / pools**

Collections and dynamic objects

**Runtime and native backend**

Allocation · Destruction · Resource cleanup · ABI · Thread safety

The target is deterministic resource management, low runtime overhead, and memory safety without requiring a tracing garbage collector for normal Hertz programs.

# **2. Core ownership rules**

Hertz should start with five fundamental rules.

| Rule           | Behaviour                                                          |
| -------------- | ------------------------------------------------------------------ |
| One owner      | Every non-Copy value has one active owner                          |
| Move           | Assigning or passing a non-Copy value by value transfers ownership |
| Copy           | Copy types can be duplicated implicitly                            |
| Shared borrow  | Multiple immutable references are allowed                          |
| Mutable borrow | One exclusive mutable reference is allowed                         |

These rules should be enforced in the semantic analysis and MIR verification stages.

## **2.1 Copy and non-Copy types**

Hertz needs a compiler-maintained type classification.

| Type                       | Default ownership         |
| -------------------------- | ------------------------- |
| `None`                     | Copy                      |
| `bool`                     | Copy                      |
| `int`                      | Copy                      |
| `float`                    | Copy                      |
| Small tuple of Copy fields | Copy                      |
| `str`                      | Move / borrow             |
| `bytes`                    | Move / borrow             |
| `list[T]`                  | Move / borrow             |
| `dict[K, V]`               | Move / borrow             |
| `set[T]`                   | Move / borrow             |
| User-defined classes       | Move / borrow             |
| File and socket handles    | Unique / linear ownership |

A user-defined class should not automatically become Copy just because all its fields are Copy. That would create unexpected duplication semantics when classes later contain resources or mutable state.

### **Implementation**

Add a type property to the type system:

```rust
enum OwnershipKind {
    Copy,
    Move,
}

struct TypeProperties {
    ownership: OwnershipKind,
    needs_drop: bool,
    is_sized: bool,
}
```

A more complete implementation should derive these properties recursively for tuples and other aggregate types.

For example:

```python
age: int = 25
age_copy: int = age

users: list[str] = ["A", "B"]
users_new: list[str] = users
```

The integer assignment copies the value. The list assignment moves ownership.

After the second assignment, `users` is no longer a valid owning binding.

**Important:** Do not implement Copy by calling Rust's `Clone` indiscriminately. Copy must mean a cheap, compiler-approved duplication of the value representation.

## **2.2 Move semantics**

A move transfers ownership from one binding to another.

```python
users: list[str] = ["A", "B"]

active_users: list[str] = users

print(active_users)
```

The compiler should reject this:

```python
print(users)
```

Because `users` has already been moved.

### **Required compiler behaviour**

1. Resolve the source binding.
2. Determine whether its type is Copy.
3. If Copy, emit a copy operation.
4. If non-Copy, emit a move operation.
5. Mark the source binding or move path as uninitialized.
6. Reject subsequent reads until reinitialization.

A move must not be represented as an ordinary assignment in MIR. It needs a distinct ownership operation.

Suggested MIR operations:

```rust
enum OwnershipOperation {
    Copy {
        source: Place,
        destination: Place,
    },
    Move {
        source: Place,
        destination: Place,
    },
}
```

The actual MIR design should integrate these operations into the existing assignment and operand representation rather than creating a disconnected ownership-only IR.

## **2.3 Shared borrowing**

Shared borrowing allows a function to inspect a value without taking ownership.

For Hertz, use Python-compatible type annotations:

```python
def print_users(users: Borrow[list[str]]) -> None:
    print(users)
```

Calling it should not move the list:

```python
users: list[str] = ["A", "B"]

print_users(users)
print(users)
```

Multiple shared borrows should be permitted:

```python
first: Borrow[list[str]] = users
second: Borrow[list[str]] = users
```

While shared borrows are active, mutation must be rejected.

```python
users: list[str] = ["A", "B"]

view: Borrow[list[str]] = users

users.append("C")  # Error while view is live
```

### **Implementation requirements**

- Track shared borrow creation.
- Track the borrowed source place.
- Track the lifetime of the borrow.
- Permit multiple compatible shared borrows.
- Reject mutation while shared borrows are live.
- Reject moves while shared borrows are live.
- End borrows at their last valid use where possible.

`Borrow[T]` should be a built-in type constructor understood by the compiler, not a runtime wrapper that necessarily allocates memory.

## **2.4 Mutable borrowing**

Mutable borrowing grants exclusive access to a value.

```python
def add_user(users: MutableBorrow[list[str]]) -> None:
    users.append("C")
```

Usage:

```python
users: list[str] = ["A", "B"]

add_user(users)

print(users)
```

The compiler should permit exactly one active mutable borrow of a given overlapping memory region.

This should be rejected:

```python
first: MutableBorrow[list[str]] = users
second: MutableBorrow[list[str]] = users
```

This should also be rejected while a mutable borrow is active:

```python
users: list[str] = ["A", "B"]

view: MutableBorrow[list[str]] = users

print(users)  # Conflicting access while mutable borrow is live
```

The compiler should distinguish:

- Reading through the mutable borrow.
- Mutating through the mutable borrow.
- Accessing the original owner while the mutable borrow remains active.

### **Implementation**

Represent a mutable borrow as an exclusive loan:

```rust
enum BorrowKind {
    Shared,
    Mutable,
}

struct BorrowRecord {
    id: BorrowId,
    place: Place,
    kind: BorrowKind,
    region: RegionId,
}
```

Borrow records must be associated with control-flow regions and places, not merely variable names.

# **3. Lifetime architecture**

This is one of the most important parts of Hertz ownership.

Hertz must prevent references from outliving the values they reference.

## **3.1 Lifetime inference first**

Do not begin by exposing complicated lifetime syntax to users.

Initially, Hertz should infer lifetimes for local borrows.

Example:

```python
def inspect(data: Borrow[list[int]]) -> None:
    print(data)

def main() -> None:
    values: list[int] = [10, 20, 30]
    inspect(values)
```

The borrow exists for the duration of the call and ends when the compiler determines it is no longer needed.

### **Initial lifetime rules**

- A borrow cannot outlive its owner.
- A mutable borrow cannot overlap with conflicting borrows.
- A moved value cannot be borrowed.
- A borrowed value cannot be moved while the borrow is active.
- A function cannot return a borrow to a local variable.
- A borrow cannot be stored somewhere that outlives its source.
- A borrow cannot survive an unsupported asynchronous suspension point.

## **3.2 Non-lexical lifetimes**

Hertz should implement NLL-style borrow expiration.

Consider:

```python
users: list[str] = ["A", "B"]

view: Borrow[list[str]] = users
print(view)

users.append("C")
```

The compiler should be able to end the borrow after its last use, allowing the mutation.

A purely lexical borrowing system would unnecessarily reject this.

### **Implementation approach**

Use control-flow analysis:

1. Build the control-flow graph.
2. Calculate variable and borrow use locations.
3. Calculate live ranges.
4. End borrows after their final valid use.
5. Check conflicts at each relevant program point.

A standard backwards dataflow analysis can be used to calculate liveness.

Do not use source-code line numbers as the primary lifetime representation. Lifetimes must be based on control flow.

## **3.3 Returning borrowed values**

Do not support arbitrary borrowed return values in the first ownership release.

They require a correct relationship between input and output lifetimes.

Later, Hertz can support Python-compatible generic annotations with explicit lifetime parameters, for example:

```python
def first(
    items: Borrow[list[int]]
) -> Borrow[int]:
    ...
```

This example is only illustrative. The compiler must establish which input lifetime the returned borrow belongs to. The annotation alone is not sufficient.

A future lifetime model could use a type representation such as:

```plaintext
Borrow[T, Lifetime]
MutableBorrow[T, Lifetime]
```

The lifetime parameter can be expressed in Python grammar-compatible type syntax. It must not introduce Rust-specific `&` or `&mut` syntax.

# **4. Ownership-aware compiler architecture**

Ownership must be implemented across the compiler pipeline, not as an isolated semantic check.

## **4.1 Recommended pipeline**

1. **Parser**

   Parse Python-compatible Hertz syntax and type annotations.
2. **Type resolution**

   Resolve `Copy`, `Borrow[T]`, `MutableBorrow[T]`, aggregate types and generic constraints.
3. **Ownership analysis**

   Identify moves, copies, borrows, reborrows, initialization and invalid accesses.
4. **HIR / semantic representation**

   Preserve ownership intent and source diagnostics.
5. **MIR construction**

   Lower operations into explicit ownership-aware places and operands.
6. **MIR ownership verification**

   Verify borrow conflicts, move paths, lifetimes, drop requirements and control-flow joins.
7. **Optimization**

   Apply safe optimizations while preserving ownership and destruction semantics.
8. **Backend and runtime**

   Generate native code with correct allocation, moves, borrows and cleanup.

## **4.2 Compiler module responsibilities**

The exact module names should follow the current workspace conventions, but the responsibility boundaries should be explicit.

| Module            | Responsibility                                       |
| ----------------- | ---------------------------------------------------- |
| Type system       | Copy classification, borrow types, drop requirements |
| Semantic analysis | Ownership rules and diagnostics                      |
| HIR               | Preserve source-level ownership intent               |
| MIR               | Represent ownership transfers and places             |
| Borrow checker    | Borrow conflicts and lifetime validity               |
| Drop elaboration  | Insert destruction and cleanup operations            |
| Runtime           | Allocation, deallocation, object layout              |
| Codegen           | Preserve ownership semantics in generated code       |
| Linker            | Resolve runtime functions and ABI dependencies       |

Do not make the runtime responsible for enforcing source-level ownership rules.

# **5. Ownership analysis implementation**

## **5.1 Introduce Place and MovePath**

A binding-only model is not enough. Hertz needs to understand ownership of individual fields.

Consider:

```python
class User:
    name: str
    age: int

user: User = User("Alex", 25)
```

The compiler needs to distinguish the ownership of:

- `user`
- `user.name`
- `user.age`

Suggested representation:

```rust
struct Place {
    local: LocalId,
    projections: Vec<Projection>,
}

enum Projection {
    Field(FieldId),
    ConstantIndex(u64),
    Dereference,
}
```

A `MovePath` represents an independently tracked ownership region.

This supports:

- Moving an entire object.
- Moving one field.
- Borrowing one field.
- Borrowing multiple disjoint fields.
- Tracking partially initialized objects.

### **Partial moves**

```python
name: str = user.name
print(user.age)
```

If the type permits partial field moves, `user.age` can remain valid while `user.name` is moved.

However, using the entire `user` object must be rejected until the moved field is reinitialized or the object is otherwise restored.

Initially, support partial moves only for statically known struct-like fields and tuples. Dynamic collection indices should not receive the same treatment.

## **5.2 Initialization tracking**

Every tracked move path should have an initialization state.

```rust
enum InitState {
    Uninitialized,
    Initialized,
    MaybeInitialized,
}
```

The checker must distinguish:

- Never initialized.
- Initialized and available.
- Moved or uninitialized.
- Initialized on some control-flow paths but not others.

For branch joins, use a conservative merge.

Example:

```python
items: list[int] = [1, 2]

if condition:
    other: list[int] = items

print(items)
```

Because `items` is moved on one path but not the other, the read must be rejected unless the compiler can prove the condition or the program explicitly reinitializes the binding on every path.

### **Control-flow merge**

| Branch A      | Branch B    | Merged state      |
| ------------- | ----------- | ----------------- |
| Initialized   | Initialized | Initialized       |
| Moved         | Moved       | Moved             |
| Initialized   | Moved       | Maybe initialized |
| Uninitialized | Initialized | Maybe initialized |

The merged state must be checked before every subsequent read.

# **6. Borrow checker implementation**

The borrow checker should operate on MIR and use dataflow analysis.

## **6.1 Borrow conflict matrix**

| Existing borrow  | New operation                | Result   |
| ---------------- | ---------------------------- | -------- |
| Shared           | Shared borrow                | Allowed  |
| Shared           | Mutable borrow               | Rejected |
| Shared           | Move                         | Rejected |
| Shared           | Mutation                     | Rejected |
| Mutable          | Shared borrow                | Rejected |
| Mutable          | Mutable borrow               | Rejected |
| Mutable          | Move                         | Rejected |
| Mutable          | Mutation through same borrow | Allowed  |
| No active borrow | Move                         | Allowed  |
| No active borrow | Shared borrow                | Allowed  |
| No active borrow | Mutable borrow               | Allowed  |

This matrix applies to overlapping memory regions. Two disjoint fields can potentially be borrowed independently.

## **6.2 Borrow overlap analysis**

A borrow checker that only compares variable IDs will be too restrictive.

For example:

```python
first: MutableBorrow[str] = user.name
second: MutableBorrow[int] = user.age
```

If these are genuinely separate fields, both mutable borrows can be valid.

But this should be rejected:

```python
first: MutableBorrow[User] = user
second: MutableBorrow[str] = user.name
```

The first borrow overlaps the second.

Implement place-overlap checks based on projections.

Suggested interface:

```rust
fn places_overlap(
    left: &Place,
    right: &Place,
    type_context: &TypeContext,
) -> bool;
```

The function should conservatively report overlap when the compiler cannot prove two places are disjoint.

For dynamic indices, assume overlap unless a safe proof is available.

## **6.3 Reborrowing**

Reborrowing is necessary for practical APIs.

Example:

```python
def update(data: MutableBorrow[list[int]]) -> None:
    inspect(data)

def inspect(data: Borrow[list[int]]) -> None:
    print(data)
```

Hertz should allow a temporary shared reborrow from a mutable borrow.

The original mutable borrow must not be used while the shared reborrow is active.

The borrow checker should model parent and child borrow relationships instead of treating every borrow as independent.

# **7. MIR ownership design**

This is the most important implementation boundary.

The existing Hertz ownership prototype should evolve into a proper MIR ownership model. Do not keep ownership as frontend-only metadata.

## **7.1 Required MIR concepts**

```rust
struct OwnershipInfo {
    move_paths: Vec<MovePath>,
    borrows: Vec<BorrowRecord>,
    drop_flags: Vec<DropFlag>,
}

struct MovePath {
    id: MovePathId,
    place: Place,
    parent: Option<MovePathId>,
    children: Vec<MovePathId>,
}

struct DropFlag {
    path: MovePathId,
    state: InitState,
}
```

The real design should avoid redundant ownership state. In particular, initialization state and drop flags should be related but not treated as identical concepts.

## **7.2 Required MIR operations**

The MIR must represent at least:

```rust
enum Operand {
    Copy(Place),
    Move(Place),
    Constant(Constant),
}
```

Borrow operations:

```rust
enum BorrowOperation {
    Shared {
        source: Place,
        destination: LocalId,
    },
    Mutable {
        source: Place,
        destination: LocalId,
    },
}
```

Cleanup operations:

```rust
enum CleanupOperation {
    Drop(Place),
    DropIfInitialized(Place),
}
```

These are conceptual structures, not a proposal to add a second parallel instruction system if the existing MIR already has equivalent abstractions.

## **7.3 Drop elaboration**

Drop elaboration should run after ownership checking and before backend code generation.

Its job is to insert destruction operations on every valid exit path.

Consider:

```python
def process() -> None:
    users: list[str] = ["A", "B"]

    if condition:
        return

    print(users)
```

The generated program must release the owned list whether execution:

- Reaches the end of the function.
- Returns early.
- Breaks from a loop.
- Continues a loop.
- Exits through an exception.
- Exits through a supported cancellation path.

Partial moves require conditional destruction.

If one field is moved, the destructor must not attempt to destroy that field again.

**Do not implement drop insertion as a simple lexical scope stack.** Control-flow exits and partial moves require MIR-level analysis.

# **8. Runtime memory architecture**

The runtime should support several allocation strategies, but each must have a clear purpose.

## **8.1 Recommended allocation model**

| Allocation strategy | Use case                                | Initial priority |
| ------------------- | --------------------------------------- | ---------------- |
| Stack               | Local scalar and small value storage    | P0               |
| Heap                | Dynamic lists, strings and objects      | P0               |
| Arena               | Compiler-owned temporary data           | P1               |
| Pool                | Frequently allocated fixed-size objects | P2               |
| Slab                | Repeated object-size allocation         | P2               |
| Reference counting  | Explicitly shared ownership             | P2               |
| Copy-on-write       | Demonstrated read-heavy workloads       | P3               |

The initial user-facing language should not expose every allocator.

Hertz should provide a safe allocation interface that can later support custom allocation strategies.

## **8.2 Runtime value representation**

The existing Rust `Value` prototype is useful for validating semantics, but it should not automatically become the final native ABI.

A native representation should be designed explicitly.

For example:

```rust
struct RuntimeObjectHeader {
    type_id: TypeId,
    flags: u32,
    ref_count: usize,
}

struct RuntimeAllocation {
    header: RuntimeObjectHeader,
    payload: ObjectPayload,
}
```

This is an illustrative design. Not every object needs a reference count.

A unique-owned list, for example, should not pay atomic reference-counting overhead simply because the runtime supports shared objects.

### **Recommended object categories**

1. Inline Copy values.
2. Unique-owned heap values.
3. Borrowed views.
4. Explicitly shared reference-counted values.
5. Runtime-managed resource handles.

The compiler should know the category of each value.

## **8.3 Unique ownership**

Default heap objects should use unique ownership.

For example:

```python
users: list[str] = ["A", "B"]
```

The compiler should generate a single owning allocation with deterministic destruction.

Moving `users` should transfer the owning handle, not duplicate the underlying collection.

## **8.4 Reference counting**

ARC should be an optional sharing mechanism, not the default for all objects.

Use it when multiple owners must independently retain a value beyond a local borrow.

Recommended categories:

- Local non-atomic reference counting for single-threaded shared values.
- Atomic reference counting for explicitly thread-safe shared values.
- Weak references to break ownership cycles.

Atomic ARC on every object would increase allocation and access overhead and undermine the purpose of unique ownership.

## **8.5 Cycles**

Reference counting alone cannot reclaim cyclic object graphs.

Hertz must define a cycle policy before declaring ARC stable.

Recommended approach:

- Start with unique ownership and borrowing.
- Add explicit shared ownership.
- Add weak references.
- Document that strong reference cycles are not automatically reclaimed in the initial ARC implementation.
- Evaluate a cycle collector only if real workloads justify the additional complexity.

Do not silently introduce a full tracing garbage collector as a fallback for ownership mistakes.

# **9. Resource management**

Hertz needs deterministic cleanup for resources beyond memory.

Examples:

- File handles.
- Network sockets.
- Database connections.
- Locks.
- Native operating-system handles.
- GPU resources.

Use ownership-based resource management.

```python
def read_file(path: str) -> bytes:
    file: File = File.open(path)
    data: bytes = file.read()
    return data
```

The file must be closed on all supported exits, including early return and exceptions.

### **Runtime requirements**

- Destruction is deterministic.
- Cleanup runs exactly once.
- Partial initialization is handled.
- Cleanup ordering is defined.
- Cleanup cannot accidentally access already-destroyed fields.
- Destructors should not be permitted to invalidate compiler ownership assumptions.
- Destruction behaviour during panic/unwind must be explicitly specified.

The compiler needs drop elaboration and the runtime needs a stable destructor calling convention.

# **10. Concurrency and async ownership**

Do not implement thread safety as an afterthought.

The ownership model should be designed so that it can eventually support concurrent programs without changing its fundamental rules.

## **10.1 Thread ownership**

Use a model inspired by Rust's `Send` and `Sync` traits.

Conceptually:

- `Send`: ownership can move to another thread.
- `Sync`: shared references can safely be used across threads.

These should be Hertz type-system properties, not necessarily Rust syntax or Rust trait names exposed to the user.

Example of the intended behaviour:

```python
worker_data: list[int] = [1, 2, 3]
```

Moving this unique-owned value to a worker transfers ownership. The original thread must no longer access it.

## **10.2 Shared concurrency**

For shared mutable state, require an explicit synchronization mechanism.

Potential future primitives:

- Mutex
- Read/write lock
- Atomic values
- Message channels
- Actor-owned state

Do not permit unrestricted mutable shared references.

## **10.3 Async suspension**

A borrow must not remain active across an asynchronous suspension point unless the compiler can prove that the reference remains valid and the required safety properties hold.

This needs dedicated analysis of:

- Values held across `await`.
- Borrowed data captured by tasks.
- Cancellation.
- Task destruction.
- Cross-thread executor movement.
- Resource cleanup.

**Recommendation:** Do not enable general borrowed references across `await` in the first ownership implementation.

# **11. Concrete implementation plan for Hertz**

I recommend implementing this in six stages. The stages are ordered by dependency, not by how impressive a feature looks.

P0 — Required foundation

## **Phase 1 — Ownership foundation**

**Goal:** Make move and Copy semantics reliable.

Implement:

1. Central Copy/non-Copy classification.
2. Ownership metadata in type information.
3. Move operations in semantic analysis.
4. Use-after-move diagnostics.
5. Reinitialization after move.
6. Definite initialization.
7. Control-flow ownership joins.
8. Basic ownership-aware MIR operands.
9. MIR verification for move validity.
10. Regression tests.

Acceptance criteria:

- Invalid use-after-move is rejected.
- Copy values can be reused.
- Non-Copy values move correctly.
- Reassignment restores validity.
- Branches and loops cannot bypass move checks.
- Diagnostics identify the original move and invalid use.

P0 — Required foundation

## **Phase 2 — Borrow checker**

**Goal:** Introduce safe shared and exclusive references.

Implement:

1. `Borrow[T]` type.
2. `MutableBorrow[T]` type.
3. Shared borrow tracking.
4. Mutable borrow tracking.
5. Borrow overlap analysis.
6. Reborrowing.
7. NLL.
8. Borrow conflict diagnostics.
9. Borrow checking at control-flow joins.
10. MIR ownership verification.

Acceptance criteria:

- Multiple shared borrows are accepted.
- Conflicting mutable borrows are rejected.
- Shared borrow plus mutation is rejected while the borrow is live.
- Moves during active borrows are rejected.
- Valid sequential borrows are accepted.
- Borrow checking is independent of source line order and correctly models control flow.

P1 — Advanced ownership

## **Phase 3 — Advanced ownership**

**Goal:** Support practical aggregate and function ownership.

Implement:

1. Partial field moves.
2. Field-sensitive borrowing.
3. Nested field projections.
4. Generic ownership constraints.
5. Borrow return validation.
6. Lifetime escape analysis.
7. Closure capture ownership.
8. Ownership-aware function calls.
9. Ownership-aware collection operations.
10. Ownership-aware destructuring.

Acceptance criteria:

- Moving one field does not invalidate unrelated fields.
- Whole-object access after partial move is rejected.
- Borrowed returns cannot outlive their sources.
- Closure captures follow explicit ownership rules.
- Dynamic collection operations do not permit unsafe element moves.

P1 — Runtime foundation

## **Phase 4 — Runtime and destruction**

**Goal:** Make ownership semantics work in actual compiled programs.

Implement:

1. Runtime object representation.
2. Allocation interface.
3. Unique-owned heap objects.
4. Deterministic destruction.
5. Drop elaboration.
6. Conditional drop flags.
7. Exception cleanup.
8. Early-return cleanup.
9. Allocation failure handling.
10. Runtime ABI for ownership operations.

Acceptance criteria:

- Every owned allocation has one valid destruction path.
- Moved values are not destroyed twice.
- Partially moved objects destroy only initialized fields.
- Early returns execute cleanup.
- Exception paths execute cleanup.
- Runtime tests validate actual allocations and deallocations.

P2 — Sharing and performance

## **Phase 5 — Shared ownership and allocation optimization**

**Goal:** Add controlled sharing and improve allocation performance.

Implement:

1. Local ARC.
2. Atomic ARC where necessary.
3. Weak references.
4. Explicit shared ownership types.
5. Arena allocation.
6. Pool/slab allocator interfaces.
7. Allocation profiling.
8. Optional small-string optimization.
9. Collection layout optimization.
10. Copy-on-write only where benchmarked.

Acceptance criteria:

- Shared references retain correct ownership.
- Reference counts cannot underflow or overflow silently.
- Weak references cannot access destroyed objects.
- Cycles have documented behaviour.
- Allocation optimizations preserve observable program behaviour.

P2 — Concurrency

## **Phase 6 — Concurrency and async safety**

**Goal:** Make ownership safe under concurrent execution.

Implement:

1. Thread-transfer constraints.
2. Immutable cross-thread sharing.
3. Explicit synchronized mutable sharing.
4. Task-scoped ownership.
5. Async suspension checks.
6. Cancellation cleanup.
7. Cross-thread destruction rules.
8. Thread sanitizer tests.
9. Stress tests.
10. Concurrency benchmarks.

Acceptance criteria:

- Invalid cross-thread ownership transfers are rejected.
- Shared mutation requires synchronization.
- Cancellation does not leak owned resources.
- No data races occur in supported concurrency patterns.
- Destruction remains correct across threads.

# **12. Suggested crate and module structure**

Keep the current Rust implementation. Add ownership responsibilities to the existing compiler crates rather than introducing an unrelated ownership subsystem.

A possible structure:

```plaintext
crates/
├── hertz-types/
│   ├── ownership.rs
│   ├── properties.rs
│   ├── borrow_types.rs
│   └── constraints.rs
│
├── hertz-semantic/
│   ├── ownership/
│   │   ├── mod.rs
│   │   ├── move_analysis.rs
│   │   ├── initialization.rs
│   │   ├── borrow_analysis.rs
│   │   ├── place_overlap.rs
│   │   ├── lifetime.rs
│   │   └── diagnostics.rs
│   └── ...
│
├── hertz-mir/
│   ├── place.rs
│   ├── operand.rs
│   ├── ownership.rs
│   ├── move_path.rs
│   ├── borrow.rs
│   ├── drop_flags.rs
│   └── verifier.rs
│
├── hertz-codegen/
│   ├── ownership_lowering.rs
│   ├── drop_elaboration.rs
│   ├── allocation.rs
│   └── ...
│
└── hertz-runtime/
    ├── memory/
    │   ├── allocator.rs
    │   ├── heap.rs
    │   ├── arena.rs
    │   ├── pool.rs
    │   └── ownership.rs
    ├── objects/
    │   ├── header.rs
    │   ├── string.rs
    │   ├── list.rs
    │   └── dict.rs
    ├── resources/
    │   └── ...
    └── abi/
        └── ownership.rs
```

This is a proposed target structure, not a claim that these files already exist. Reuse existing modules where they already provide the same responsibility.

# **13. Testing strategy**

Ownership tests need to cover more than whether a Rust function returns the expected result.

Hertz must validate three independent properties:

1. The compiler accepts valid programs.
2. The compiler rejects invalid programs.
3. The generated native program executes with correct ownership and cleanup behaviour.

## **13.1 Compile-pass tests**

Examples:

- Copy values used repeatedly.
- Move followed by reinitialization.
- Multiple shared borrows.
- Sequential mutable borrows.
- Non-overlapping field borrows.
- Valid NLL cases.
- Correct resource cleanup.

## **13.2 Compile-fail tests**

Examples:

- Use after move.
- Double mutable borrow.
- Shared borrow plus conflicting mutation.
- Move while borrowed.
- Borrow after move.
- Use of uninitialized binding.
- Invalid partial move.
- Borrow escaping its owner.
- Invalid closure capture.
- Unsupported borrow across async suspension.

Every compile-fail test should assert a stable diagnostic code, not merely that compilation fails.

Suggested diagnostic categories:

| Code    | Error                                 |
| ------- | ------------------------------------- |
| HRT2201 | Use after move                        |
| HRT2202 | Use of uninitialized value            |
| HRT2203 | Conflicting shared and mutable borrow |
| HRT2204 | Multiple active mutable borrows       |
| HRT2205 | Move while borrowed                   |
| HRT2206 | Borrow outlives owner                 |
| HRT2207 | Invalid partial move                  |
| HRT2208 | Invalid borrow across suspension      |

Keep the existing HRT2201 diagnostic stable if it is already part of the project.

## **13.3 Runtime tests**

Add tests for:

- Drop exactly once.
- No double destruction.
- No leaked unique-owned allocation.
- Correct partial field destruction.
- Correct cleanup during exceptions.
- Correct cleanup during early return.
- Correct allocation failure handling.
- ARC retain/release balance.
- Weak reference invalidation.
- Resource closure.
- Thread-safe destruction.

## **13.4 Performance tests**

Use realistic workloads and measure:

| Metric                | Why                    |
| --------------------- | ---------------------- |
| Median execution time | Typical performance    |
| p95 execution time    | Tail latency           |
| Peak RSS              | Memory footprint       |
| Allocation count      | Allocation overhead    |
| Allocated bytes       | Heap pressure          |
| Deallocation count    | Cleanup overhead       |
| Copy count            | Unexpected duplication |
| Compile time          | Compiler cost          |

Compare against the current Hertz implementation and suitable reference implementations. Do not claim an ownership model is faster based solely on microbenchmarks or a single execution-time measurement.

# **14. What Hertz should explicitly avoid**

These decisions matter as much as the features being implemented.

| Avoid                                        | Reason                                                      |
| -------------------------------------------- | ----------------------------------------------------------- |
| ARC on every object                          | Unnecessary overhead                                        |
| Default tracing GC                           | Weakens deterministic ownership model and adds runtime cost |
| Implicit deep copying                        | Expensive and surprising                                    |
| Hidden cloning during moves                  | Breaks ownership guarantees                                 |
| Raw pointers in ordinary user code           | Makes safety difficult to enforce                           |
| Manual free as normal API                    | Creates double-free and leak risks                          |
| One global arena for all allocations         | Incorrect lifetime boundaries                               |
| Unrestricted interior mutability             | Undermines borrow checking                                  |
| Runtime-only ownership checks                | Too late to prevent invalid programs                        |
| Borrowing based only on lexical scope        | Rejects valid programs and mishandles control flow          |
| Implementing all allocators before profiling | Adds complexity without evidence                            |

# **15. Ownership architecture across v0.0.6 and v0.0.7**

This document is the long-term ownership architecture. It does not define the complete v0.0.6 release contract. The authoritative v0.0.6 scope is `docs/versions/v0.0.6.md`; this section assigns the ownership work to the correct release without weakening the architecture or safety requirements.

| Capability | v0.0.6 release boundary | v0.0.7 architecture target |
|---|---|---|
| Copy/non-Copy classification | Supported scalar/value subset, centrally classified and tested | Extend to managed and aggregate values |
| Move semantics and use-after-move | Supported subset; reject invalid reads and allow valid reinitialization | Extend to field-sensitive and aggregate move paths |
| Definite initialization and CFG joins | Conservative supported control-flow cases | Complete path-sensitive move/drop elaboration |
| Shared/mutable source borrowing | Not advertised as a supported native language feature | Full source semantics, MIR lowering and verification |
| NLL and reborrowing | Experimental MIR cases may be tested, but do not constitute full language support | CFG lifetime inference, parent/child reborrows and escape checks |
| Partial moves and drop flags | Deferred | Implement with field-sensitive initialization and destruction |
| Managed-value ABI and native references | Deferred | Stable, versioned ABI with native integration tests |
| Deterministic destruction | Only conservative currently supported cases; no complete managed-object guarantee | Complete drop glue, conditional cleanup and exceptional exits |
| ARC, weak references, async ownership | Deferred | Separate later design and implementation milestones |

**v0.0.6 release rule:** advertise only the tested scalar Copy/Move and conservative ownership subset. Parser acceptance, internal borrow MIR, hand-authored verifier tests or runtime helpers do not prove that source borrowing is supported end-to-end. Do not claim full Rust-like ownership, complete NLL, a stable managed-value ABI or deterministic destruction for unsupported managed objects.

**v0.0.7 rule:** preserve the normative invariants in this document. Implement the advanced ownership architecture through source semantics, verified MIR, destruction, native ABI and executable tests; do not weaken safety checks to make individual tests pass.

# **16. Recommended engineering order**

Do not implement all six phases in parallel. The dependency order should be:

Copy / Move classificationMove and initializationanalysisOwnership-aware MIRShared and mutable borrowingNLL and lifetime analysisMIR ownership verificationDrop elaborationNative runtime ownership ABIPartial moves and advancedlifetimesARC and weak referencesAllocator optimizationConcurrency and asyncownership

The most important dependency is:

**Ownership semantics → MIR → destruction → runtime ABI → optimization.**

Do not reverse this order. A fast allocator cannot compensate for an incorrect ownership model.

# **17. Final architecture decisions to freeze**

These are the decisions I recommend documenting as the Hertz ownership specification.

| Decision                   | Recommended policy                            |
| -------------------------- | --------------------------------------------- |
| Language syntax            | Python-compatible syntax only                 |
| Compiler implementation    | Rust                                          |
| Default non-Copy behaviour | Move                                          |
| Copy behaviour             | Only explicitly compiler-approved Copy types  |
| Default references         | Shared borrow                                 |
| Mutable access             | Exclusive mutable borrow                      |
| Lifetime model             | Inferred NLL first                            |
| Borrow checking            | MIR-based dataflow analysis                   |
| Field borrowing            | Place-sensitive                               |
| Default heap ownership     | Unique ownership                              |
| Shared ownership           | Explicit ARC                                  |
| Cycle handling             | Weak references; document initial limitations |
| Memory cleanup             | Deterministic destruction                     |
| Allocation                 | Stack, heap, then specialized allocators      |
| Concurrency                | Ownership transfer and synchronized sharing   |
| Native code generation     | Ownership-aware lowering                      |
| CPython dependency         | None                                          |

## **Feedback loop: risks and verification**

There are four areas where this architecture could fail if implementation is rushed:

1. **MIR correctness:** If ownership is checked only in semantic analysis, later compiler transformations may invalidate the guarantees. The MIR verifier must independently validate ownership.
2. **Drop correctness:** Partial moves, exceptions and early returns are difficult cases. They need dedicated tests before the runtime is considered reliable.
3. **Lifetime complexity:** NLL and field-sensitive borrowing should be built incrementally. Attempting generic lifetime inference, closures and async simultaneously would create a large debugging surface.
4. **Performance assumptions:** ARC, arenas, pools and COW should not be enabled indiscriminately. Measure allocation pressure and actual workloads first.

To verify implementation progress, use three separate test suites: compile-pass/compile-fail ownership tests, native runtime destruction tests, and performance benchmarks. Run memory tooling such as AddressSanitizer and Valgrind where applicable; use Rust-side tools such as Miri for supported implementation-level unsafe-code checks. These tools complement, but do not replace, Hertz's own semantic tests.

**Release assignment:** The foundational scalar Copy/Move and conservative control-flow ownership subset is the v0.0.6 deliverable. Full borrowing/NLL, native reference lowering, complete destruction and a stable ownership ABI are v0.0.7 architecture work, not v0.0.6 release gates. Keep ARC, advanced allocators and concurrency as later milestones.

The next engineering artifact should be a dedicated `docs/ownership-architecture.md` specification and a dependency-ordered ownership task register, with each task linked to its compiler module and acceptance tests.

# v0.0.7 Ownership Architecture and Completion Playbook
## Detailed solutions, implementation algorithms, integration contracts and acceptance gates

**Purpose.** This section turns OWN-A through OWN-H and HZ06-OWN-001 through HZ06-OWN-050 into implementable v0.0.7 engineering work. It is written against the current partial implementation described above. It is a target plan, not a claim that the work below is already implemented or a v0.0.6 release gate.

**Primary objective.** No advanced ownership feature is considered complete merely because its type parses, a semantic check exists, a hand-authored MIR fixture verifies, or a Rust runtime helper works. The supported Hertz source must preserve ownership through semantic analysis, MIR, verification, drop elaboration, Cranelift, runtime ABI, linking and native execution. This end-to-end architecture is targeted at v0.0.7 and later.

## A. Non-negotiable engineering invariants

The implementation must preserve these invariants at every compiler boundary:

1. **One authoritative owner state.** Each non-Copy move path has one valid owning state. A move invalidates the source path before any subsequent read.
2. **Copy is type-directed.** A value is copied only if the central type-properties query says it is Copy. Rust Clone is not a substitute for Hertz Copy.
3. **Loans identify places.** A loan points to a typed place, not just a source variable name.
4. **Loan identity is stable.** Every source borrow maps to one unique function-local BorrowId. Copies of a shared reference preserve the same BorrowId; moving a mutable reference transfers the binding without creating a new loan.
5. **Borrow checking is path-sensitive.** At a control-flow join, state is merged from every reachable predecessor. A fact that holds on only one path cannot be assumed on all paths.
6. **NLL is use-driven.** A loan is live where the reference can still be used, not merely until the lexical block ends.
7. **Unknown overlap is treated as overlap.** The checker may prove two places disjoint only when their projections and type layout justify that proof.
8. **A parent loan is suspended while a child reborrow is live.** It resumes only after all children that suspend it have ended on the current path.
9. **Borrowed values cannot escape their owners.** Return, storage, capture and call contracts must preserve a proven lifetime relationship.
10. **Every initialized owned value is destroyed exactly once.** Moved or uninitialized paths are not destroyed; partially initialized aggregates destroy only initialized subpaths.
11. **Backend consumes verified MIR only.** Cranelift must reject unverified or unelaborated ownership instructions.
12. **ABI rules are explicit.** Generated code and runtime agree on layout, calling convention, ownership transfer, error handling and cleanup.
13. **No silent fallback.** Unsupported ownership constructs produce a stable diagnostic. They must never be compiled as ordinary pointer or scalar operations.
14. **Documentation follows evidence.** The supported-feature matrix is updated only after the corresponding source, MIR and native tests pass.

## B. Target compiler pipeline and pass ordering

Use the existing crates and module conventions. The following is a logical pass order; it is not a requirement to create every suggested file as a new module.

```text
Hertz source
  |
  v
Parser / AST
  |
  v
Type resolution and type properties
  |
  v
Semantic ownership checks
  |  - explicit borrow forms
  |  - move / Copy decisions
  |  - early source diagnostics
  v
HIR / typed semantic representation
  |
  v
MIR lowering
  |  - Place and projections
  |  - Move / Copy operands
  |  - CreateReference / ReferenceRead
  |  - function contracts
  v
MIR CFG construction
  |
  v
MIR ownership analyses
  |  1. definite initialization / move paths
  |  2. reference use-def and liveness
  |  3. region inference / NLL
  |  4. overlap and conflict checking
  |  5. reborrow and escape checking
  v
MIR ownership verifier
  |
  v
Drop elaboration
  |
  v
Post-elaboration MIR verifier
  |
  v
Cranelift ownership lowering
  |
  v
Hertz runtime ABI
  |
  v
Linker / native executable
```

**Required ordering constraints**

- Type properties and source diagnostics precede MIR ownership lowering.
- Source-generated loan IDs and binding metadata precede interprocedural propagation and NLL.
- Function call/return contracts must be modelled before borrowed parameters or returned references are accepted.
- Liveness and CFG state must be stable before replacing conservative lexical loan endings with NLL.
- Move paths and initialization states precede drop flags.
- Drop flags and drop elaboration precede native destruction codegen.
- The native ABI must be frozen before Cranelift emits ownership calls.
- The post-elaboration verifier must run before codegen.

Do not combine all analyses into one mutable pass. Prefer explicit input/output facts and independently testable passes. If the existing compiler architecture requires a combined pass, preserve the same logical boundaries and expose intermediate facts for verifier tests.

## C. Shared internal data model

Use existing structures where possible. The following is the minimum conceptual contract that all ownership passes must agree on.

### C.1 Place and projections

A Place is a root local plus a sequence of projections. Projections must be typed and validated against layout/type metadata.

- Field(FieldId): a statically known field.
- ConstantIndex(index): a statically known fixed index where the aggregate supports it.
- DynamicIndex(index_local): a runtime index; conservatively overlaps other dynamic/unknown indices unless a sound proof exists.
- Dereference: access through a reference; valid only when the reference binding and loan are active and the referent type matches.

A place resolver must reject unknown fields, invalid tuple indices, unsupported dynamic projections and type mismatches before creating a loan. Do not encode an arbitrary source expression as a fake Place.

### C.2 Loan record and reference binding

A loan record must contain:
- BorrowId.
- Origin Place.
- BorrowKind (Shared or Mutable).
- Referent Type.
- Region/liveness facts.
- Optional parent BorrowId for reborrows.
- Origin source span.
- Function/call boundary identity when imported through a call.

A reference binding must contain:
- Local or SSA identity.
- BorrowId.
- BorrowKind.
- Referent Type.
- Binding state (Bound, Moved, Uninitialized, MaybeBound).
- Optional parent/child relationship metadata.

Do not store a mutable alias count as the authoritative source of truth. Alias counts can be derived for diagnostics or optimization, but the sound state is a path-sensitive set/map of live bindings per CFG point.

### C.3 Ownership and initialization state

Use distinct facts for:
- Is the place initialized?
- Is the place moved?
- Is the place borrowed?
- Does the place require drop?
- Is a runtime drop flag required?

Do not collapse all of these into one boolean.

At a join, the analysis must retain a conservative state for every reachable predecessor. If one branch moves a place and another leaves it initialized, the merged place is MaybeInitialized and cannot be read as definitely initialized.

## D. Detailed solution for every ownership task

# OWN-A — Type and semantic ownership contracts

### HZ06-OWN-001 — Central ownership type properties

**Problem to prevent:** Different compiler stages independently deciding whether a type is Copy or needs destruction can cause semantic/codegen disagreement.

**Solution**
1. Keep one authoritative type-properties API in hertz-types.
2. Return at least ownership kind, needs_drop and sizedness; add reference capability and aggregate information where required.
3. Make the query recursive for tuples and fixed aggregates. A tuple is Copy only when every element is Copy and the language's aggregate policy allows it.
4. Treat str, bytes, list, dict, set, named class instances and resource handles as non-Copy unless a future explicit language rule says otherwise.
5. Keep Borrow[T] and MutableBorrow[T] distinct: shared reference bindings are Copy at the binding level; mutable reference bindings are Move.
6. Add table-driven tests for every built-in type and nested aggregate.
7. Require semantic analysis, MIR lowering and drop elaboration to call the same type-properties API.

**Implementation flow:** Type definition -> properties query -> semantic operand classification -> MIR Copy/Move operand -> drop requirement query.

**Acceptance:** No duplicate Copy/Move switch statements remain in compiler crates; tests prove the same classification is observed by semantic analysis and MIR lowering.

### HZ06-OWN-002 — Reference type variants

**Solution**
1. Preserve Borrow[T] and MutableBorrow[T] as distinct type variants, not aliases for T or opaque Any.
2. Add helpers to obtain referent type and capability without discarding the wrapper.
3. Make assignment compatibility exact by default: Borrow[T] cannot be assigned to MutableBorrow[T]; MutableBorrow[T] may be temporarily reborrowed as Borrow[T] only through explicit reborrow rules, not a normal type cast.
4. Define variance conservatively. Do not introduce covariance/contravariance until lifetime and mutability rules are proven.
5. Reject references to unsupported unsized or incomplete types until the runtime representation is specified.
6. Keep references non-owning: dropping a reference binding ends its loan; it does not destroy the owner.

**Acceptance:** Type tests cover nested Borrow[list[int]], MutableBorrow[User], mismatched capabilities, wrong referent types and illegal coercions.

### HZ06-OWN-003 — Python-style annotation parsing

**Solution**
1. Parse Borrow[T] and MutableBorrow[T] through the existing generic-subscript grammar.
2. Do not introduce Rust '&' or '&mut' syntax.
3. Preserve nested generic arguments and source spans in the AST.
4. Reject malformed arity, missing type arguments and invalid expressions in type position.
5. Ensure parser output is independent of semantic resolution; unknown names are diagnosed in type resolution, not silently converted to Any.

**Acceptance:** Parser fixtures cover nested generics, whitespace, aliases if supported, malformed syntax and source-span accuracy.

### HZ06-OWN-004 — Explicit borrow expression model

**Solution**
1. Recognize borrow(owner) and borrow_mut(owner) as explicit builtin expressions.
2. Resolve the operand to a typed Place. The first supported source subset may be a named local; later subsets add fields and indices.
3. Require the destination annotation to match capability and referent type.
4. Reject unknown owners, temporary values without a stable owner, moved/uninitialized owners and unsupported projections.
5. Assign a source-origin identity that lowering can map deterministically to BorrowId.
6. Do not let a borrow expression silently allocate a copy of the owner.

**Acceptance:** Compile-pass local borrow fixtures and compile-fail tests for unknown, moved, temporary and type/capability-mismatched owners.

### HZ06-OWN-005 — Normative borrow semantics

**Solution**
1. Put a normative rule table in this document and keep implementation tests aligned with it.
2. Shared/shared overlapping loans are permitted.
3. Shared/mutable and mutable/mutable overlapping loans are rejected while their live regions overlap.
4. Moving or mutating an owner is rejected while an incompatible overlapping loan is live.
5. Reading the owner is rejected while an overlapping mutable loan is live.
6. Access through a valid mutable reference is allowed; access through a shared reference is read-only.
7. Reborrowing suspends the parent capability for the child lifetime.
8. A reference cannot outlive its owner or be stored/returned/captured beyond a proven lifetime.
9. Define function-call transfer and return rules before allowing borrowed parameters/returns.
10. State exactly which source forms v0.0.6 supports; unsupported forms must produce diagnostics rather than implicit conversions.

**Acceptance:** Every rule has at least one positive test and one negative test where applicable. The normative matrix and test corpus must agree.

### HZ06-OWN-006 — Source-span ownership diagnostics

**Solution**
1. Preserve spans on borrow origin, owner declaration, reference binding, each use, conflicting access and return/storage site.
2. Introduce structured diagnostic data rather than constructing only a formatted string.
3. For conflicts, show the new operation as the primary span and the earlier loan origin as a secondary label.
4. For use-after-move, label the move site and invalid read site.
5. For escape, label the owner declaration, borrow creation and escape point.
6. Keep diagnostic codes stable; improve messages without changing codes unless an intentional diagnostic migration is documented.

**Acceptance:** Snapshot/structured tests assert code, primary span and secondary labels for each diagnostic category.

# OWN-B — Source borrow lowering and loan provenance

### HZ06-OWN-007 — Stable source loan IDs

**Solution**
1. Allocate BorrowId values in deterministic source traversal order within each function.
2. Reserve IDs for all borrow origins before lowering if lowering order can be changed by CFG construction.
3. Keep IDs unique within a function and pair them with FunctionId when stored globally.
4. Copies of a shared reference retain the same BorrowId.
5. Mutable-reference moves transfer the binding to the destination; they do not allocate a new loan.
6. Reborrows allocate a new child BorrowId and record the parent.
7. Verify duplicate IDs, missing IDs and invalid parent references.

**Acceptance:** Repeated compilation of the same source produces identical loan IDs and MIR dumps; duplicate/missing-ID MIR is rejected.

### HZ06-OWN-008 — Owner-place resolution

**Solution**
1. Add a typed place-resolution routine shared by borrow creation, field access, mutation and move analysis.
2. Start with local roots; resolve fields through class/tuple type metadata.
3. Resolve constant indices only for aggregates where the index has stable semantic meaning.
4. Represent dynamic indices explicitly and use conservative overlap.
5. Reject dereference projections until a valid reference binding supplies the referent place.
6. Return both Place and resolved type so the borrow annotation can be checked.
7. Preserve the complete source span for diagnostics.

**Acceptance:** Tests prove correct local/field/tuple place resolution and rejection of invalid field/index/dereference forms.

### HZ06-OWN-009 — Emit CreateReference

**Solution**
1. Lower only a semantically validated borrow expression.
2. Populate destination, referent Place, BorrowId, BorrowKind, referent Type, region and optional parent.
3. Do not infer a region from a single source line; use provisional conservative regions only until NLL is implemented.
4. Verify destination type equals the matching Borrow[T] or MutableBorrow[T].
5. Emit CreateReference before the first reference use and after owner initialization.
6. Ensure the instruction is included in both loan verification and reference-binding dataflow.

**Acceptance:** Source fixtures produce the exact expected CreateReference and the MIR verifier accepts valid records and rejects malformed records.

### HZ06-OWN-010 — Populate ReferenceBinding metadata

**Solution**
1. Derive reference bindings from source lowering, not hand-authored test metadata.
2. Insert binding state on CreateReference.
3. Update it on CopyReference, MoveReference, assignment, EndBorrow and control-flow joins.
4. Keep binding identity separate from loan identity: multiple shared bindings can point to one loan.
5. Verify that each bound reference local's declared type agrees with loan capability and referent type.
6. Reject reads from moved, uninitialized, maybe-bound or ended bindings unless the analysis proves a valid state.

**Acceptance:** Source-to-MIR tests inspect binding maps before and after copy, move, overwrite and branch joins.

### HZ06-OWN-011 — Reference-valued MIR reads

**Solution**
1. Preserve reference provenance in typed MIR values.
2. ReferenceRead must carry local/value identity, BorrowId, capability and reference type.
3. Prohibit provenance-erasing LoadLocal for Borrow[T]/MutableBorrow[T].
4. Do not treat ReferenceRead as dereferencing the referent; dereference is a separate operation with a Place and access mode.
5. Verify that the binding points to the same active loan and capability.
6. Prevent coercion to Any/object from erasing ownership metadata.

**Acceptance:** Valid reference reads verify; forged loan IDs, wrong capability and provenance-erasing loads fail with stable MIR diagnostics.

### HZ06-OWN-012 — Remove HRT3114 for supported cases

**Solution**
1. Maintain an explicit support matrix for source forms.
2. Remove HRT3114 only for local initializers, assignments or expressions whose lowering is fully implemented and verified.
3. Keep HRT3114 (or a more precise successor) for unsupported projections, standalone temporaries, unsupported call contexts and other unimplemented forms.
4. Add a regression test for every removed diagnostic path.
5. Ensure a previously rejected program either lowers to correct MIR or continues to fail clearly; never silently accept an unsupported construct.

**Acceptance:** The supported subset compiles through MIR; unsupported cases still fail at the earliest correct stage.

# OWN-C — Reference propagation and function contracts

### HZ06-OWN-013 — Shared-reference local assignment

**Solution**
1. Treat shared-reference assignment as a copy of the binding, not a copy of the owner.
2. Preserve the exact BorrowId and referent Place.
3. Add a new binding alias in the dataflow state.
4. End the underlying loan only after all live aliases are dead on every reachable path.
5. Do not use a global integer alias count; use per-program-point binding sets.
6. At branch joins, union possible live aliases conservatively.

**Acceptance:** Two or more shared aliases remain valid; ending one alias does not end the loan while another alias remains live; branch-specific aliases are handled safely.

### HZ06-OWN-014 — Mutable-reference assignment

**Solution**
1. Treat mutable-reference assignment as a move of the reference binding.
2. Mark the source binding Moved on the outgoing path.
3. Preserve the same BorrowId at the destination.
4. Reject source reads after the move.
5. Reject use of both source and destination as if they independently owned the mutable capability.
6. At CFG joins, use MaybeMoved/MaybeBound state where paths differ and reject unsafe reads.

**Acceptance:** Mutable transfer preserves one exclusive binding and all use-after-move tests fail with the expected diagnostic.

### HZ06-OWN-015 — Reassignment and overwrite

**Problem with current approximation:** Static alias counting is not path-sensitive. It can end a loan too early on one path or retain it unnecessarily on another.

**Solution**
1. Replace the alias count as a correctness mechanism with a dataflow state: for each BorrowId, track the set of reference bindings that may be live at each CFG point.
2. On overwrite, kill the destination's old binding on that path before installing the new binding.
3. If the old BorrowId has no remaining live binding and no SSA/call/return use, mark it dead at that point.
4. If another alias may remain on any incoming path, keep the loan live.
5. Model self-assignment and assignment from an alias carefully: read/transfer the source before killing the destination if both refer to the same loan.
6. For mutable reference replacement, perform the move atomically in the abstract state: source becomes moved, destination receives the binding.
7. For a new borrow expression, validate conflicts against the state after the overwritten binding is ended, but do not end other aliases.
8. Add branch and loop tests before replacing the current conservative implementation.

**Acceptance:** Replacing the final alias ends the old loan; replacing one of several shared aliases does not; branch-dependent alias states remain safe; no owner becomes mutable while an alias can still be used.

### HZ06-OWN-016 — Borrowed parameter import

**Solution**
1. Define a function signature contract for each borrowed parameter: capability, referent type and input lifetime region.
2. At a call site, resolve the actual argument Place/reference binding and check the requested capability.
3. Create a call-scoped loan or pass the existing loan identity through the call boundary according to one documented ABI/IR model. Do not invent an unrelated callee loan.
4. In callee MIR, create a parameter binding associated with the imported contract.
5. End the call-scoped loan after the call's final use unless a valid return contract transfers a related borrow.
6. Reject passing a shared reference to a mutable parameter, overlapping mutable arguments and owner mutation during the call.
7. Support nested calls and recursion with function-local identities plus explicit call-boundary mapping.
8. Keep borrowed parameters rejected until semantic, MIR and call ABI behavior all exist.

**Acceptance:** Source tests cover shared/mutable parameters, nested calls, two arguments borrowing overlapping places, disjoint places and invalid capability conversion.

### HZ06-OWN-017 — Call and return contracts

**Solution**
1. Initially support no borrowed return, or only a narrowly defined return tied to a named input lifetime contract.
2. Never allow a function to return a reference to a local variable.
3. Represent input/output lifetime relationships in typed function metadata and MIR.
4. At each call, substitute caller regions for the callee's abstract input regions.
5. Verify the returned reference is tied to a live caller-owned place and does not outlive it.
6. Reject ambiguous relationships when multiple inputs could be the source and the signature does not specify which one.
7. Treat closure/environment returns separately; captured references must satisfy the closure's lifetime.
8. Document the supported return subset before exposing it in the language.

**Acceptance:** Compile-fail tests reject local-reference returns and ambiguous escapes; positive tests prove only explicitly supported input-tied returns.

# OWN-D — NLL and CFG lifetime analysis

### HZ06-OWN-018 — Reference use graph

**Solution**
1. Build a CFG with explicit basic blocks, terminators and successor/predecessor edges.
2. Collect definitions and uses of every reference local and reference-valued SSA result.
3. Treat passing a reference to a call, returning it, storing it, capturing it and dereferencing it as uses.
4. Track reference aliases through CopyReference and MoveReference.
5. Treat a move as killing the source binding and defining the destination binding.
6. Record use spans for diagnostics but base liveness on CFG locations, not line numbers.

**Acceptance:** The generated use-def graph matches hand-checked fixtures for branches, loops, calls and returns.

### HZ06-OWN-019 — Backward reference liveness

**Solution**
Use a standard backwards dataflow fixed point.

For each block:
- USE[B] contains reference values used before being defined in B.
- DEF[B] contains reference values defined or killed in B.
- LIVE_OUT[B] is the union of LIVE_IN for all successors.
- LIVE_IN[B] = USE[B] union (LIVE_OUT[B] minus DEF[B]).

Iterate blocks in reverse postorder until no set changes. For loops, continue until the fixed point converges; do not impose a one-pass approximation. Model edge-specific uses if terminators or block arguments carry references.

**Acceptance:** Tests compare liveness sets for straight-line code, diamonds, nested branches, loop back-edges and early returns.

### HZ06-OWN-020 — Region inference

**Solution**
1. Derive each loan's live points from the liveness of all bindings that refer to it.
2. A shared loan remains live while any alias is live.
3. A moved mutable binding transfers liveness to the destination.
4. Include uses in callees according to the call contract.
5. Constrain every live point to occur after loan creation and before owner destruction/move.
6. Derive region membership from CFG points/edges, not source line intervals.
7. Keep region representation explicit in MIR so the verifier can independently check it.

**Acceptance:** Region facts are deterministic and match expected per-block/per-edge liveness for all CFG fixtures.

### HZ06-OWN-021 — NLL EndBorrow placement

**Solution**
1. After liveness reaches a fixed point, find the last use of each loan on each outgoing path.
2. Insert EndBorrow on the edge or block where no successor can use the loan.
3. If different branches have different last uses, place edge-specific endings or split critical edges.
4. Do not end a loan at a join if any successor still needs it.
5. Do not insert duplicate EndBorrow operations for the same loan on one path.
6. Re-run the MIR verifier after insertion.
7. Keep lexical cleanup as a conservative fallback only where the analysis cannot prove an earlier end.

**Acceptance:** NLL positive fixture allows owner mutation immediately after last reference use; negative fixture rejects mutation before last use; MIR shows deterministic EndBorrow placement.

### HZ06-OWN-022 — Loop-carried references

**Solution**
1. Treat loop headers and back-edges as ordinary CFG fixed-point edges.
2. Include reference values used in the next iteration in LIVE_OUT/LIVE_IN.
3. A borrow created in a loop body must not be ended before a later iteration can use it.
4. A per-iteration borrow must be ended on every loop exit and before an incompatible next-iteration operation.
5. Model break and continue as distinct CFG exits with cleanup edges.
6. Reject a reference whose owner is moved/destroyed on a path while the reference remains live.
7. Add tests for borrow outside loop, borrow inside loop, reassignment each iteration, break, continue and loop-carried alias.

**Acceptance:** No premature EndBorrow across a back-edge and no stale loan after loop exit.

### HZ06-OWN-023 — CFG join correctness

**Solution**
1. Define explicit merge operators for initialization, move state, reference binding state and loan state.
2. Merge only reachable predecessors.
3. Use a lattice such as Initialized/Moved/Uninitialized/MaybeInitialized for move paths and Bound/Moved/Uninitialized/MaybeBound for reference bindings.
4. For loans, preserve any loan that may be live on an incoming path.
5. Record path conditions only if the compiler has a sound predicate representation; otherwise merge conservatively.
6. Re-run transfer functions until the CFG dataflow fixed point stabilizes.
7. Reject reads/accesses when the merged state does not prove safety.

**Acceptance:** Diamond and nested-branch fixtures prove that one-path moves, one-path borrow endings and one-path aliases cannot be mistaken for unconditional facts.

### HZ06-OWN-024 — Post-NLL verifier

**Solution**
1. Independently recompute or validate liveness/region facts rather than trusting frontend metadata.
2. Check every ReferenceRead/dereference/call use has an active matching loan.
3. Check every EndBorrow occurs after all uses on that path.
4. Check no incompatible owner access occurs while an overlapping loan may be live.
5. Check every loan has one valid origin and compatible parent relationship.
6. Check region points are reachable and ordered.
7. Reject malformed MIR with stable diagnostic codes.

**Acceptance:** Mutation tests deliberately corrupt each invariant and prove the verifier rejects the corrupted MIR.

# OWN-E — Conflict, reborrow and escape analysis

### HZ06-OWN-025 — Source-level conflict analysis

**Solution**
1. Make MIR ownership analysis authoritative; retain semantic checks for earlier, clearer diagnostics.
2. Compare loan Places using the shared overlap routine.
3. Permit shared/shared overlap.
4. Reject shared/mutable and mutable/mutable overlap while live.
5. Include mutation and move as conflicting accesses.
6. Use CFG live-loan state rather than the current lexical environment alone.
7. Keep semantic and MIR diagnostic codes aligned.

**Acceptance:** Every conflict class is covered by source and MIR tests; valid sequential borrows pass.

### HZ06-OWN-026 — Owner access restrictions

**Solution**
1. Classify each access as read, mutation, move, borrow or destruction.
2. Compare the accessed Place with every possibly live loan Place.
3. Under shared loans, permit reads but reject mutation/move/destruction.
4. Under mutable loans, reject direct owner reads, mutation, move and destruction; permit access through the active mutable reference.
5. Permit owner access after the loan is ended on all relevant paths.
6. Distinguish access through the reference from direct access to the owner.
7. Apply the same rules to field projections.

**Acceptance:** Tests prove owner access is blocked only while a conflicting loan is live and becomes legal after NLL end.

### HZ06-OWN-027 — Projection-aware overlap

**Solution**
1. Represent fields and indices in Place projections.
2. Two different fields of the same struct are disjoint only if the layout/type model guarantees separate fields.
3. Two different constant indices are disjoint only for aggregate types where elements are independently addressable.
4. Dynamic indices conservatively overlap unless range analysis proves disjointness.
5. A whole-object place overlaps every child projection.
6. A field and a nested child field overlap when their projection prefixes overlap.
7. Dereference projections are compared through known loan origins; unknown provenance means conservative overlap.
8. Keep layout identity stable through monomorphization and codegen.

**Acceptance:** Positive tests allow disjoint fields; negative tests reject whole-object/field overlap and unknown dynamic-index overlap.

### HZ06-OWN-028 — Reborrow creation

**Solution**
1. Require an active parent reference binding.
2. Create a child BorrowId and record parent BorrowId.
3. Shared parent -> shared child is allowed.
4. Mutable parent -> shared child is allowed and suspends parent mutation while child lives.
5. Mutable parent -> mutable child is allowed only as an exclusive reborrow and suspends all parent access while child lives.
6. Shared parent -> mutable child is rejected.
7. Child referent Place must be within the parent's authorized place.
8. Child lifetime cannot exceed parent lifetime.

**Acceptance:** Tests cover each parent/child capability combination, invalid source and child-place escape.

### HZ06-OWN-029 — Reborrow suspension/resumption

**Solution**
1. Track parent-child edges and active child sets at each CFG point.
2. Parent access is suspended while any child that conflicts with that access may be live.
3. Ending one child does not resume the parent if another child remains live.
4. At branch joins, merge child sets conservatively.
5. At loop back-edges, ensure child state converges and does not leak across iterations.
6. Early return/break/continue ends children before parent cleanup.
7. Resume the parent only after the final relevant child ends on the current path.

**Acceptance:** Nested, sibling, branch and loop reborrow tests prove no early parent resumption and no permanently suspended parent after all children end.

### HZ06-OWN-030 — Escape and storage checking

**Solution**
1. Classify storage destinations: local stack binding, aggregate field, heap object, global/static, closure environment, function return and task state.
2. Associate every reference with an owner region and lifetime constraints.
3. Permit local storage only when destination lifetime is within owner lifetime.
4. Reject global/static storage of a local borrow.
5. Reject returning a borrow to a local owner.
6. Permit input-tied borrowed returns only through explicit function lifetime contracts.
7. Reject closure capture when the closure can outlive the owner; support borrowed captures only for non-escaping closures whose lifetime is proven.
8. Reject storing references in heap objects unless the type/lifetime model can prove the object does not outlive the owner.
9. Treat async suspension as an escape boundary until task-state ownership is implemented.

**Acceptance:** Compile-fail fixtures cover return, global storage, heap storage, escaping closure and unsupported suspension; positive local non-escaping cases pass.

### HZ06-OWN-031 — Lifetime diagnostic quality

**Solution**
1. Create structured diagnostic payloads for borrow origin, owner origin, conflicting operation and CFG path.
2. Show the primary error at the invalid operation.
3. Add secondary labels at borrow creation and owner declaration.
4. For branch-sensitive errors, identify the predecessor/path that keeps the loan live when practical.
5. Keep diagnostic generation deterministic.
6. Avoid claiming an exact path if the analysis only knows a conservative set of paths; say “may still be borrowed” instead.

**Acceptance:** Snapshot tests verify codes, labels, spans and honest path wording.

# OWN-F — Move paths and deterministic destruction

### HZ06-OWN-032 — Move-path model

**Solution**
1. Create a root MovePath for every owned local.
2. Create child MovePaths for supported fields and fixed aggregate elements.
3. Link each child to its parent and retain the canonical Place.
4. Track initialization/move state per path.
5. Whole-place reads require every required child to be initialized.
6. Whole-place moves invalidate the root and descendants.
7. Field moves invalidate only the selected field and make the parent partially initialized.
8. Dynamic collection elements remain conservatively tracked as the collection as a whole until element-level ownership can be proven.

**Acceptance:** Move-path tests cover roots, nested fields, tuples, whole-object moves and invalid child projections.

### HZ06-OWN-033 — Partial move checking

**Solution**
1. Permit partial moves only from types with a well-defined field layout and drop policy.
2. After moving one field, allow unaffected fields to be read if the type's semantics permit it.
3. Reject whole-object read, pass or move while any required field is uninitialized.
4. Permit reinitialization of the moved field.
5. Recompute aggregate initialization when all required fields are restored.
6. Reject partial moves from types with custom destructors if the destructor requires the whole intact object, unless a safe language rule is explicitly designed.
7. Do not permit partial moves through unknown/dynamic indices.

**Acceptance:** Tests cover field move, unaffected field read, whole-object rejection, reinitialization and custom-drop restrictions.

### HZ06-OWN-034 — Drop requirements

**Solution**
1. Define needs_drop in central type properties.
2. Scalars and non-owning references do not need drop.
3. Strings, bytes, collections, owned class objects and resource handles need drop when they own runtime resources.
4. Aggregate drop is derived from fields plus any supported user-defined destructor.
5. Define destructor order: fields are destroyed in reverse initialization/declaration order after any permitted user destructor.
6. Restrict user-defined destructors initially: no resurrection, no moving out fields unless explicitly modelled, and no unsafe reentrant access to a partially destroyed object.
7. Specify panic/error behavior during destruction; the initial release may abort on a second panic rather than attempt unsafe double unwinding.

**Acceptance:** Type-property tests and destructor-order tests cover every supported type family.

### HZ06-OWN-035 — Drop flags

**Solution**
1. Derive whether a place is definitely initialized, definitely moved or maybe initialized at each program point.
2. Emit a runtime drop flag only when static analysis cannot determine the state at compile time.
3. Use one flag per independently droppable move path where partial initialization requires it.
4. Set the flag after successful initialization.
5. Clear it on move and after destruction.
6. On reassignment, destroy the old initialized value before storing the new one, unless assignment semantics explicitly transfer into an uninitialized destination.
7. Ensure flags are initialized before any branch that may inspect them.

**Acceptance:** MIR tests validate flag state through branches, partial moves, loops and reassignment.

### HZ06-OWN-036 — Drop elaboration pass

**Solution**
1. Run only after move/initialization and borrow verification.
2. Compute cleanup obligations for every owned MovePath.
3. Insert explicit Drop or DropIfInitialized instructions.
4. Build cleanup blocks for each exit edge.
5. Preserve reverse initialization order.
6. Split critical edges when different predecessors require different cleanup.
7. Make the pass idempotent or mark elaborated MIR so it cannot run twice accidentally.
8. Run a dedicated post-drop verifier that rejects missing, duplicated or out-of-order drops.

**Acceptance:** Before/after MIR snapshots show expected cleanup; malformed drop MIR is rejected.

### HZ06-OWN-037 — Exit-path cleanup

**Solution**
1. Represent normal return, early return, break, continue and supported error/unwind as explicit CFG exits.
2. Compute the initialized owned paths live at each exit.
3. Insert cleanup for exactly those paths.
4. Clean inner scopes before outer scopes.
5. Clean fields in reverse initialization order.
6. On break/continue, clean values whose scope is exited but retain values belonging to the loop's enclosing scope.
7. On return, clean all local owned values except the returned/transferred value.
8. On error propagation, preserve the error result while cleaning all other live owned values.
9. Define whether v0.0.6 supports unwinding; if it does not, still guarantee cleanup for explicit error returns and document panic behavior.

**Acceptance:** Instrumented tests prove cleanup on every supported exit kind and no cleanup of transferred return values.

### HZ06-OWN-038 — Reassignment cleanup

**Solution**
1. Treat assignment to an initialized non-Copy destination as replacement.
2. Evaluate the right-hand side first according to language evaluation order.
3. Verify source/destination aliasing and borrow conflicts.
4. Drop the previous destination value exactly once before installing the new value, or use a safe temporary/commit sequence if assignment can fail.
5. Mark the destination uninitialized during a fallible replacement if necessary; restore initialized state only after successful construction.
6. Clear source drop state on move.
7. For references, end the old loan only when no live binding or use remains; reference drop itself does not destroy the owner.
8. Add self-assignment and alias assignment cases.

**Acceptance:** Runtime counters show exactly one destruction for overwritten values, zero destruction for moved-from values and correct cleanup after failed construction.

# OWN-G — Native ownership ABI and Cranelift integration

### HZ06-OWN-039 — Freeze native value ABI

**Solution**
1. Define a versioned ABI document and a machine-readable layout/contract test where practical.
2. Specify primitive layout, managed handle layout, alignment, ownership state, argument passing, return values and error results.
3. Use opaque handles for runtime-managed objects; do not expose Rust String/Vec layout as a public ABI.
4. Specify whether reference values are fat or thin handles and how referent type/capability is checked.
5. Define caller-owned, callee-owned, borrowed and transferred argument/return conventions.
6. Define runtime initialization and shutdown.
7. Define symbol names, calling convention, target triples and ABI version checks.
8. Define panic/unwind policy and allocation-failure behavior.
9. Keep ABI representation independent of internal Rust struct changes.

**Acceptance:** ABI layout tests and compiler/runtime conformance tests agree on every supported target.

### HZ06-OWN-040 — Runtime ownership primitives

**Solution**
Expose a minimal C-compatible or otherwise Cranelift-compatible ABI. Exact names must follow the existing runtime conventions, but required operations include:
- allocate/construct managed object;
- validate a handle and retrieve type/metadata;
- obtain shared access;
- obtain exclusive mutable access;
- transfer ownership without incrementing/decrementing accidentally;
- release/drop an owned object;
- drop-if-initialized where runtime flags are required;
- report allocation/runtime errors.

Every function must document which arguments are borrowed, consumed or returned as owned. Runtime functions must validate stale/invalid handles where handles are used. Do not rely on Rust panic crossing the native ABI boundary.

**Acceptance:** ABI-level tests validate valid calls, invalid handles, ownership transfer, errors and exactly-once release.

### HZ06-OWN-041 — Cranelift reference lowering

**Solution**
1. Keep the current rejection until ABI operations and drop elaboration are ready.
2. Add codegen lowering for each supported MIR instruction individually.
3. Lower ReferenceRead to a verified handle/reference value, not an ordinary integer or pointer.
4. Lower CreateReference using the source Place and runtime/stack reference representation defined by the ABI.
5. Lower CopyReference without cloning the owner.
6. Lower MoveReference while invalidating the source slot in generated state.
7. Lower EndBorrow as a compile-time lifetime boundary unless the chosen ABI requires a runtime check; do not emit unnecessary runtime reference counting for a static borrow.
8. Lower MutatePlace only after borrow verifier proves exclusive access.
9. Reject unsupported projection, escape or lifetime forms before object emission.
10. Keep verifier-before-codegen as a hard precondition.

**Acceptance:** Each supported ownership MIR fixture produces a linked native binary; unsupported instructions still fail explicitly.

### HZ06-OWN-042 — Native function call ABI

**Solution**
1. Define parameter ownership modes in the function signature metadata.
2. For owned parameters, transfer ownership to the callee and invalidate the caller's source as required.
3. For shared borrowed parameters, pass a non-owning reference handle valid for the call/declared lifetime.
4. For mutable borrowed parameters, pass an exclusive reference representation and prevent overlapping caller access.
5. Define return ownership separately from parameter ownership.
6. Generate callee prologue bindings from the verified contract.
7. Generate caller-side loan end/ownership restoration at the correct post-call point.
8. Support recursion and indirect calls only when the callable signature carries the same ABI metadata.

**Acceptance:** Native tests cover direct/indirect calls, nested calls, recursion where supported, owned transfer, shared/mutable borrowing and return contracts.

### HZ06-OWN-043 — Native drop glue

**Solution**
1. Generate or select drop glue for each type with needs_drop.
2. Drop glue must recursively destroy owned fields in the documented order.
3. Use drop flags for partially initialized aggregates.
4. Make drop glue idempotence unnecessary by ensuring the caller clears ownership/drop state after successful drop; debug builds may detect duplicate drop attempts.
5. Ensure the runtime and generated code agree on who invokes drop glue.
6. Keep destructors from unwinding across the ABI unless the runtime has a fully specified unwind contract.
7. Test nested aggregates and resource handles.

**Acceptance:** Native instrumentation proves correct field order and exactly-once destruction.

### HZ06-OWN-044 — ABI misuse rejection

**Solution**
1. Validate ABI version before linking/execution.
2. Validate argument/return layouts at compile time.
3. Reject a reference whose capability does not match the callee signature.
4. Reject a borrow that escapes the caller-owned region.
5. Reject ownership transfer from an already moved/uninitialized place.
6. Reject unresolved runtime symbols and incompatible target triples.
7. Reject MIR that has not passed ownership and drop verification.
8. Surface a precise diagnostic instead of emitting an invalid object.

**Acceptance:** Negative ABI tests prove every invalid contract fails before native execution.

### HZ06-OWN-045 — Native memory-safety tests

**Solution**
1. Add test-only runtime counters for allocation, retain/transfer if applicable, drop and live objects.
2. Test stale handles, invalid handles, double drop, use-after-drop, moved-from access and mismatched capability.
3. Test cleanup on normal return, early return, error path, loop exit and reassignment.
4. Run AddressSanitizer on supported native builds and Valgrind where available.
5. Use Miri for applicable Rust runtime internals and unsafe code.
6. Keep compiler acceptance/rejection tests separate from sanitizer tests.
7. Test release builds as well as debug builds; debug assertions are not the safety contract.

**Acceptance:** No leaks/double-drops/use-after-free in the supported corpus, and compiler negative tests reject invalid programs before runtime.

# OWN-H — End-to-end and release qualification

### HZ06-OWN-046 — Source compile-pass corpus

**Solution**
1. Organize fixtures by semantic feature: copy/move, shared borrow, mutable borrow, aliases, reborrow, calls, NLL, fields and destruction.
2. Each fixture must compile from Hertz source using the real CLI/compiler path.
3. Where native support is promised, run the produced binary and assert output/exit status.
4. Keep expected MIR snapshots for key ownership transformations.
5. Use minimal one-feature-per-fixture programs before combined stress programs.

**Acceptance:** Every supported feature has at least one source compile-pass fixture; native-required features execute natively.

### HZ06-OWN-047 — Source compile-fail corpus

**Solution**
1. Add one minimal invalid program per rule.
2. Assert stable diagnostic code and relevant source spans.
3. Include use-after-move, use-after-end, conflicting borrows, move/mutation while borrowed, invalid reborrow, escape, invalid function contract and unsupported async suspension.
4. Add adversarial branch/loop variants, not only straight-line examples.
5. Ensure errors are emitted by the intended compiler stage and are not hidden by unrelated parser/type errors.

**Acceptance:** All negative fixtures fail for the intended reason and no invalid program reaches codegen.

### HZ06-OWN-048 — MIR adversarial corpus

**Solution**
1. Construct malformed MIR for duplicate/missing BorrowIds, bad parent references, invalid region endpoints and mismatched reference types.
2. Construct CFGs with a loan ended on one branch but live on another.
3. Construct loop-carried reference and use-after-EndBorrow cases.
4. Corrupt reference binding state after move/copy.
5. Corrupt move paths, initialization state and drop flags.
6. Run both pre-drop and post-drop verifiers.
7. Assert stable diagnostics and no panics.

**Acceptance:** The verifier rejects every malformed case and accepts valid compiler-generated MIR.

### HZ06-OWN-049 — Platform qualification

**Solution**
1. Run the full Rust workspace suite on Linux and Windows.
2. Run the Hertz source ownership corpus on both platforms.
3. Run native ownership ABI/linking and destruction tests on both platforms.
4. Record OS, architecture, Rust toolchain, target triple, Cranelift version/configuration and commit SHA.
5. Use actual Windows CI; cross-compilation alone is not execution evidence.
6. Keep sanitizer availability/results separate by platform.
7. Block release if a supported platform has no evidence for a promised feature.

**Acceptance:** CI artifacts identify the exact commit and platform for every pass/fail result.

### HZ06-OWN-050 — Ownership release audit

**Solution**
1. Reconcile task.md, docs/ownership.md, docs/ownership-architecture.md, docs/ownership-testing.md and release notes.
2. For each task, link implementation files, test IDs and platform evidence.
3. Keep statuses distinct: Not Started, In Progress, Implemented, Verified.
4. Mark Verified only after the acceptance evidence exists.
5. Remove HRT3114/HRT2102 only for fully implemented source paths; retain precise diagnostics for unsupported cases.
6. Publish a compatibility matrix listing supported and unsupported ownership features.
7. Do not describe Hertz as Rust-equivalent or fully memory-safe beyond the verified subset.
8. Record unresolved limitations explicitly.

**Acceptance:** No task is marked complete without evidence; release notes match actual compiler behavior.

## E. Exact resolution of the ten limitations in the current implementation update

| Current limitation | Required solution | Implementation status | Owning tasks |
|---|---|---|---|
| Whole-local borrow only | Typed Place resolver for local, field, tuple and supported index projections | **Partial** — local roots work; field/index source expressions are not connected | OWN-008, 027, 032 |
| ReferenceRead without dereference | Add verified Dereference/reference-place operation that checks active binding and referent type | **Partial** — typed named-local dereference is verified; projected places and native lowering remain pending | OWN-011, 025, 026, 041 |
| No backward liveness/NLL | CFG use-def graph, fixed-point liveness, region inference and edge-specific EndBorrow | **Partial** — BorrowId liveness and path-conservative endings exist; region inference/edge splitting remain open | OWN-018–024 |
| Static alias count not path-sensitive | Replace count with per-CFG-point alias/binding dataflow | **Partial** — static count removed from lowering; binding and loan state are merged conservatively, but full path-sensitive alias identities remain open | OWN-013, 015, 023 |
| Borrowed parameter import absent | Function signature loan contracts and caller-to-callee mapping | **Pending** — HRT2102 remains | OWN-016, 017, 042 |
| Reborrow parent/child incomplete | Child loan graph, parent suspension/resumption and CFG merge | **Partial foundation** — MIR has parent identity/suspension checks; source reborrow creation and full path handling are absent | OWN-028, 029 |
| Escape checking incomplete | Owner-region constraints for return, storage, capture and async boundaries | **Pending** — borrowed returns and parameters remain restricted | OWN-017, 030 |
| No move paths/drop flags/drop elaboration | Place tree, partial initialization, conditional drop flags and cleanup CFG | **Partial** — structural MovePath tree exists; move-state transfer and drop elaboration remain pending | OWN-032–038 |
| Cranelift rejects ownership | Keep rejection until versioned ABI, drop elaboration and per-instruction lowering are implemented | **Intentionally gated** — runtime ABI v1 currently covers string handles only; generated ownership MIR is rejected | OWN-039–044 |
| Diagnostics lack complete spans | Structured diagnostics with origin/conflict/owner labels and path context | **Pending** — ownership diagnostics do not yet preserve all required source labels | OWN-006, 031 |

## F. Implementation strategy that avoids cross-workstream blockers

The work should proceed in dependency-ordered increments. Some design work can happen in parallel, but code integration must respect these gates.

### Gate 1 — Semantic contract and source provenance
Complete OWN-005/006 and OWN-007–012. At the end, supported local borrow source programs produce correct verified MIR. Do not start broad NLL or codegen on invented MIR metadata.

### Gate 2 — Reference propagation and function contracts
Complete OWN-013–017. Replace static alias counting with binding dataflow. Add borrowed parameter import and conservative return contracts. Until this gate passes, keep borrowed parameters and returns rejected.

### Gate 3 — CFG liveness and borrow safety
Complete OWN-018–031. Implement fixed-point liveness, NLL, branch/loop joins, place overlap, reborrow and escape checks. The MIR verifier independently validates the inferred facts.

### Gate 4 — Move paths and destruction
Complete OWN-032–038. Implement partial initialization only for supported aggregates. Add drop flags and cleanup for all supported exits. Run post-drop verification.

### Gate 5 — Native ABI and codegen
Complete OWN-039–045. Freeze the ABI, expose runtime primitives, lower verified operations and link native programs. Remove backend rejection only operation-by-operation after native tests pass.

### Gate 6 — Qualification and release
Complete OWN-046–050. Run source pass/fail, MIR adversarial and native destruction suites on Linux and Windows. Update all docs and task statuses from evidence.

**Parallel work that is safe**
- Write semantic rules and diagnostic design while source-to-MIR work proceeds.
- Design the native ABI while MIR analyses are developed, but do not freeze it until the ownership and destruction representation is stable.
- Prepare Linux/Windows CI and test harnesses before native ownership codegen exists.
- Add standard-library/resource ownership test requirements before implementing resource wrappers.

**Parallel work that is unsafe**
- Do not implement native reference lowering before ownership semantics and drop behavior are defined.
- Do not add borrowed function parameters before call/return contracts exist.
- Do not implement field-sensitive borrowing before typed Place/layout metadata exists.
- Do not implement drop glue before move paths and initialization dataflow are correct.
- Do not remove codegen rejection to make examples compile.
- Do not treat static alias counting as NLL or a sound lifetime proof.

## G. Test execution policy and implementation evidence

If implementation and test execution are being performed in separate passes, maintain that separation honestly:

**Implementation pass**
- Make source/compiler/runtime changes.
- Add tests and fixtures.
- Run formatting and compile/check commands needed to keep the worktree buildable.
- Do not claim the new behavior passes tests if the test suite has not been executed.
- Keep the native backend rejection until the ABI is ready.

**Verification pass**
1. Run hertz-types tests.
2. Run hertz-parser tests.
3. Run hertz-semantic tests.
4. Run hertz-mir tests.
5. Run hertz-codegen tests.
6. Run hertz-runtime tests.
7. Run CLI/end-to-end source fixtures.
8. Run full workspace tests, formatting, Clippy, release build and repository validation.
9. Run native ownership fixtures and platform CI.

A successful cargo check proves Rust code type-checks. It does not prove borrow-checker soundness. A passing MIR test proves only the MIR cases exercised. Native ownership safety requires generated Hertz programs to execute and demonstrate correct destruction.

## H. Required evidence record per task

Every OWN task must include:

```text
Task ID:
Status: Not Started | In Progress | Implemented | Verified
Problem addressed:
Normative rule:
Implementation files:
Compiler stage:
MIR operation/dataflow affected:
Dependencies:
Positive source fixtures:
Negative source fixtures:
MIR verifier tests:
Native tests:
Linux evidence:
Windows evidence:
Known limitations:
Reviewer notes:
```

Use **Implemented** only when code exists. Use **Verified** only when all acceptance evidence required for that task is recorded. A test added but not run is evidence of test authoring, not evidence of correctness.

## I. v0.0.6 ownership release contract

The v0.0.6 release must choose one of these honest outcomes:

**Outcome A — Full planned ownership scope:** OWN-A through OWN-H are all verified, including native ABI, destruction and Linux/Windows execution. Only then may the release claim the corresponding complete ownership feature set.

**Outcome B — Deliberately reduced ownership scope:** Any advanced capability not finished is explicitly deferred. The compiler rejects unsupported constructs, release notes state the narrower supported subset, and no claim of complete NLL, arbitrary reborrowing, borrowed returns, field-sensitive partial moves or native ownership is made.

There is no acceptable third outcome in which unsupported operations are allowed through codegen or documented as complete because internal Rust prototypes exist.

**Final rule:** The objective is not to remove every diagnostic. The objective is to make every supported ownership operation sound, executable and testable, while unsupported operations fail clearly. A blocker is closed only when its implementation and acceptance evidence both exist.
