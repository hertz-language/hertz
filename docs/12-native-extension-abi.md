# 12 — Hertz Native Extension ABI (proposal)

The ABI is intended only for native libraries that run without CPython. CPython extension modules and binding layers are not binary-compatible and must not be loaded as Hertz extensions.

The ABI design must specify version/capability negotiation, C-compatible entry points, ownership/lifetime transfer, error representation, thread-safety, callback rules, allocator ownership, platform compatibility, symbol visibility, package metadata and trust boundaries.

Never free runtime-owned memory with a different allocator. Validate ABI versions before calling extension code. Prevent unwinding across C ABI boundaries. Treat native extensions as trusted code unless process isolation exists.

Status: proposal only. No stable ABI or loader is implemented in 0.0.1.
