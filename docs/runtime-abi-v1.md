# Hertz Runtime ABI v1

Status: implemented as a safe Rust runtime handle-table API; not yet linked into generated native objects.

## Contract

- ABI version: `1` (`hertz_runtime::abi::runtime_abi_version`).
- String handles are unsigned 64-bit integers. Handle `0` is invalid.
- The lower 32 bits encode `slot_index + 1`; the upper 32 bits encode the slot generation.
- The runtime owns every string allocation. Generated code must never inspect Rust layouts, allocate Rust strings directly, or free runtime allocations itself.
- `string_new` copies/owns a UTF-8 Rust `String` and returns a generation-checked handle.
- `string_with` provides a borrowed `&str` only for the duration of its callback; the callback must not retain the borrow.
- `string_len` returns UTF-8 byte length, not Unicode scalar count.
- `string_into_value` consumes a handle and transfers the String allocation into the runtime `Value::Str` representation.
- `string_drop` consumes a handle and destroys the allocation.
- Null, stale, unknown, double-dropped and invalid-generation handles return `RuntimeError`; they do not dereference arbitrary pointers.

## Ownership invariants

1. Each successful `string_new` creates exactly one live owner.
2. Borrow operations do not clone or consume the string.
3. Exactly one of `string_into_value` or `string_drop` may consume a live handle.
4. A consumed handle is permanently stale, including after slot reuse (generation changes).
5. Runtime table access is synchronized; the current implementation serializes string-handle operations with one mutex.

## Safety and scope

The implementation uses safe Rust only and preserves the workspace `unsafe_code = "forbid"` policy. The handle table is process-global and currently has no explicit per-module or per-thread isolation. Slot generations are 32-bit; generation exhaustion returns an error instead of wrapping. The global table is intentionally a first ABI increment, not the final high-throughput allocator design.

## Not yet implemented

- Cranelift lowering of `str` parameters, locals, returns and concatenation through the handle ABI.
- Runtime symbol linkage from `hz build` / `hz run` and platform packaging of the runtime library.
- Bytes, lists, tuples, dictionaries, closures, object/class handles and deterministic cycle collection.
- Cross-process serialization of handles (handles are process-local and must never be persisted).
- Windows native executable end-to-end validation.

The next compiler step must define how handles are acquired/released across control-flow edges and function calls. Until that ownership analysis exists, the backend must continue rejecting native string values rather than silently leaking or double-freeing them.
