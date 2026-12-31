# RFC 0001: Versioned Hertz runtime ABI and networking

- Status: Proposed for Hertz v0.0.6
- Scope: Compiler/runtime ABI and standard-library networking prerequisites for Hertz-only web frameworks
- Compatibility target: Linux x86_64 and Windows x86_64

## Summary

Expose ownership-safe values, bounded byte I/O, TCP sockets, JSON, URL and HTTP/1.1 primitives to Hertz source programs through a versioned native ABI. Frameworks such as Crest must be implemented in `.hz` source and may not use a Rust framework shim.

## Motivation

Hertz 0.0.5 can parse a broad syntax profile but its native executable subset lacks imports, native strings/bytes, collections, errors/results and general I/O. Adding only a TCP listener is not sufficient: an HTTP implementation also needs memory-safe buffers, URL and header data, JSON, a way to surface errors, and a stable linking contract.

## Proposed layering

1. Hertz source standard-library modules (`std.bytes`, `std.json`, `std.url`, `std.net`, `std.http`).
2. Typed front-end and module resolver.
3. MIR operations for owned handles, buffer access and calls to runtime symbols.
4. Versioned runtime ABI with explicit allocation/release and error codes.
5. Platform-specific socket implementation for Linux and Windows.

No Crest routing, middleware, request or response logic is part of the runtime.

## ABI invariants

- A stable ABI version is embedded in compiler output and runtime libraries.
- Every allocated buffer and handle has one owner and one release path.
- Borrowed views cannot outlive their owning value.
- Runtime functions return explicit error/status values; panics do not cross the boundary.
- All input and output lengths are checked and bounded.
- Socket close is idempotent; accepted streams do not borrow the listener.
- Platform handles are private opaque values, never raw OS handles in Hertz source.

## Socket contract

Synchronous TCP is the initial implementation to avoid promising async semantics the language does not yet have. `bind`, `accept`, bounded `read`, `write_all`, `flush`, `shutdown`, local/peer address, timeout and `close` are needed. DNS lookup and TLS are separate modules. TLS must validate certificates and hostnames by default.

## HTTP contract

A separate parser/serializer must handle HTTP/1.1 request/status lines, headers, framing, keep-alive and bounded body reads. Reject malformed syntax, invalid header tokens, conflicting `Content-Length`/transfer-encoding, oversized headers/bodies and injection-prone response headers.

## Required implementation/test sequence

1. ABI spec and symbol/version tests.
2. Strings/bytes, collections and explicit result/error representation; generated Hertz code must call and free them.
3. Import resolution and stdlib linking.
4. TCP loopback tests from Hertz source on Linux and Windows.
5. HTTP parser/serializer conformance and real network tests.
6. Ownership, timeout, partial read/write, close, malformed input and oversized body tests.
7. Package the runtime with the compiler and inspect dependencies for forbidden CPython linkage.

## Rejected alternatives

- Rust implementation of Crest: violates the Hertz-only framework requirement.
- Shelling out to curl/netcat/python: not a Hertz runtime network API and creates uncontrolled process dependencies.
- Raw socket calls without a stable ownership/error ABI: unsafe lifetime and cleanup contract.
- Declaring v0.0.6 complete after Rust unit tests only: does not prove Hertz programs can call the APIs.

## Release gate

Do not tag v0.0.6 until a `.hz` program can import the released standard-library modules, bind to loopback, accept and respond to a real request, and pass all platform-specific checks. The tag must include matching compiler, runtime, standard library, compatibility matrix and release notes.
