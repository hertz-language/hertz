# Hertz runtime architecture and v0.0.6 network milestone

**Status:** v0.0.6 engineering plan. The current v0.0.5 executable subset is not a general-purpose runtime.

## Non-negotiable constraints

Hertz remains Python-syntax source language with strict static typing and ownership-aware values. Hertz programs must not embed, link, bundle, launch or silently fall back to CPython. Crest and its examples must be written only in Hertz. The Rust implementation in this repository is the compiler/runtime implementation and ABI provider; it is not a place to implement Crest's HTTP framework.

## Why v0.0.6 is broader than sockets

The v0.0.5 compatibility matrix documents these missing runtime capabilities: native executable strings/bytes, collections, classes, imports/modules, exceptions, JSON, a standard library and networking. A socket call alone is unusable for a Hertz HTTP framework without buffers, strings, headers, maps/lists, URL parsing, JSON and a stable way to surface I/O errors and manage ownership.

## v0.0.6 minimum runtime scope

1. Freeze a versioned native runtime ABI callable from generated Hertz code.
2. Add owned byte buffers and UTF-8 strings with explicit transfer/borrow rules.
3. Provide bounded list and string-keyed map operations needed for headers and query values.
4. Add structured runtime errors/results and safe cleanup on every error path.
5. Add module/import resolution for a standard-library namespace.
6. Add JSON encode/decode with deterministic errors and nesting/size limits.
7. Add synchronous TCP listener and stream APIs: bind, accept, read, write, flush, shutdown and close.
8. Add timeouts, bounded reads, address parsing and platform error mapping.
9. Add HTTP/1.1 primitives or a minimal parser/serializer package: request line, status line, headers, body framing, keep-alive and limits.
10. Add cancellation-safe lifecycle semantics before exposing async/concurrency.
11. Wire every public API through Hertz compiler lowering and codegen; no Rust-only API may be called by Hertz source unless it is part of the documented generated-code ABI.
12. Verify Linux x86_64 and Windows x86_64 first; other targets remain unsupported until their CI test matrix passes.

## Layering

```text
Hertz source
    |
compiler front end / typed HIR / MIR
    |
versioned Hertz runtime ABI
    +-- values: strings, bytes, collections, errors
    +-- stdlib: json, url, net, http
    +-- platform adapter
           +-- Linux sockets
           +-- Windows sockets
```

The platform adapter is compiler/runtime implementation code. It does not move any Crest framework behavior into Rust. Crest route tables, middleware, request/response API and OpenAPI code stay in `.hz` files.

## Native ABI requirements

- Symbol names and calling conventions are versioned.
- Every allocation has one owner and one documented release path.
- Borrowed data cannot outlive the owner or cross asynchronous suspension without pinning/ownership.
- Runtime errors cross the ABI as explicit status/result values; panics never cross it.
- Buffer sizes and concurrent connection counts are bounded and configurable.
- Unsafe code is isolated to reviewed platform/ABI internals; public APIs remain safe.
- No runtime ABI is declared stable until cross-platform tests and binary compatibility checks pass.

## Network contract

The first network API is synchronous and explicit. It must expose bounded read/write operations, local/peer addresses, configurable read/write timeouts, graceful shutdown and idempotent close. DNS resolution is separate from socket connection; TLS is a later layer and must verify certificates by default. No unbounded implicit task spawning.

HTTP parsing must reject malformed request lines, invalid header names, conflicting message framing, oversized headers/bodies, unsupported transfer encodings and ambiguous content lengths. HTTP responses must not allow injection through header values. Keep-alive reuse only occurs after the request body is fully consumed or the connection is closed.

## Platform rollout

- Linux x86_64: required for first runtime integration.
- Windows x86_64: required for the first v0.0.6 network release.
- macOS, ARM64 and WebAssembly: remain unsupported until separate implementations and conformance tests pass.

## Release acceptance

- Runtime ABI design and binary compatibility policy documented.
- Hertz source program imports the new stdlib modules and performs a real TCP loopback request.
- HTTP/1.1 request/response integration tests exercise malformed, partial, oversized and timed-out I/O.
- Ownership/drop tests cover successful and failed read/write/accept paths.
- Cross-platform Linux and Windows CI passes.
- Release archives contain no CPython dependency and pass the existing native compiler smoke tests.
- Compatibility matrix and release notes distinguish parsed, type-checked, lowered, executable and stdlib-supported features.

## Crest gate

Crest may depend on Hertz 0.0.6 only after the network/HTTP fixture above passes on the tagged release. Crest remains Hertz-only source. The first Crest release should include the minimal HTTP server and four documented framework stages; Stage 4 optional extensions must not be required for the core server.
