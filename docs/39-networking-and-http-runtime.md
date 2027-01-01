# Hertz standard-library network API proposal

This document specifies the intended Hertz source surface for the v0.0.6 runtime milestone. Names are provisional until compiler/ABI integration tests validate them. All framework code consuming these APIs must be Hertz source.

## Modules

- `std.net`: address, listener, stream and socket errors.
- `std.bytes`: owned byte buffers and bounded append/slice operations.
- `std.json`: JSON value parsing and deterministic serialization.
- `std.url`: request target and query parsing.
- `std.http`: HTTP/1.1 parser/serializer primitives.

## TCP surface (proposed)

```python
from std.net import TcpListener, TcpStream

listener: TcpListener = TcpListener.bind("127.0.0.1", 8080)
stream: TcpStream = listener.accept()
received: bytes = stream.read(max_bytes=4096, timeout_ms=5000)
stream.write(b"HTTP/1.1 200 OK\\r\\nContent-Length: 2\\r\\n\\r\\nOK")
stream.flush()
stream.close()
listener.close()
```

This is a design sketch, not Hertz 0.0.5-compilable syntax. Constructor and method contracts need result/error types and explicit ownership semantics. Blocking operations must have bounded timeout and maximum byte count.

## Runtime invariants

- Listener/stream handles are owned and close exactly once; close is idempotent.
- Accepted streams are independent of the listener's lifetime.
- Reads return no more than the caller's maximum and distinguish EOF, timeout and I/O error.
- Writes report partial progress or use a write-all operation with explicit timeout.
- Request buffers have configured maximum size.
- No implicit DNS, TLS, thread or task behavior is hidden in TCP methods.
- No unsafe pointer or OS handle is exposed to Hertz user code.

## HTTP contract

HTTP parsing is a separate layer over bytes, not hard-coded into socket APIs. It must enforce strict parser bounds and deterministic error classes. The stdlib HTTP layer must handle HTTP/1.1 request-line, header, body framing and response serialization before Crest uses it.

## ABI

The native ABI is versioned. Every string/byte allocation, borrowed view, map/list, and socket handle has an explicit owner and release function. Generated code must never call internal Rust methods directly; only exported ABI symbols are supported.

## Implementation phases for v0.0.6

1. Runtime ABI and ownership rules, strings/bytes/collections/results.
2. Import resolution and standard-library linking.
3. TCP loopback API and Linux + Windows platform backends.
4. HTTP/1.1 parser/serializer and protocol conformance tests.
5. Generated Hertz code integration, example app, package/dependency inspection and release gates.

A phase is complete only when Hertz source imports and uses its API and the generated native executable passes the matching test. Rust unit tests alone do not demonstrate Hertz language support.
