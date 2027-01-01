# Hertz ownership runtime ABI — prototype v1

## Status

ABI v1 is a safe Rust runtime handle-table prototype. It is **not yet the generated-code ABI**: no stable `extern "C"` shim is exposed, Cranelift does not lower ownership instructions, and object linking does not resolve ownership runtime symbols.

## Current contract

- `HERTZ_RUNTIME_ABI_VERSION` is `1`.
- `HzStringHandle` and `HzValueHandle` are opaque 64-bit integers.
- Zero is reserved as an invalid handle.
- Handles encode a slot index and generation counter. Reuse increments the generation, so stale handles cannot access a newly allocated value in the same slot.
- `string_new`/`string_with`/`string_into_value`/`string_drop` provide string allocation, shared inspection, ownership transfer and destruction.
- `value_new`/`value_with`/`value_with_mut`/`value_take`/`value_drop` provide generic runtime-value allocation, shared inspection, exclusive mutation, ownership transfer and destruction.
- Runtime table access is synchronized with a process-global mutex. The table owns each value; a successful `take` or `drop` invalidates its handle.
- No `Clone` operation is exposed for owned values. Borrow access is closure-scoped and does not return a reference beyond the table lock guard.

## Safety and failure behavior

Null, unknown, stale and already-destroyed handles return `RuntimeError`. A generation mismatch rejects stale handles after slot reuse. Shared access uses `&Value`; mutable access uses `&mut Value` while the table lock is held. Transfer removes the value from the table and returns the owned Rust value. Destruction removes the value exactly once.

## Not yet specified or implemented

- Stable C calling convention and exported symbol names.
- Platform-independent layout, alignment and target ABI rules.
- Borrowed-reference representation passed through generated functions.
- Error-code ABI and panic containment across an FFI boundary.
- Per-runtime/context handle tables, thread-affinity and shutdown semantics.
- Cranelift lowering, linker integration and native drop glue.
- ABI compatibility/version negotiation in generated object files.

The handle table is a runtime prototype and does not establish that native Hertz programs can currently call it.
