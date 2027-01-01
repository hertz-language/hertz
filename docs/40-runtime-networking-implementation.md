# Runtime networking implementation status

**Milestone:** v0.0.6 development. **Status:** partial Rust-internal implementation; not exposed to generated Hertz programs; not release-ready.

## Implemented in the Rust runtime

- `hertz_runtime::network::TcpListener`: owned synchronous TCP listener, bind, accept, local address and nonblocking mode.
- `hertz_runtime::network::TcpStream`: owned stream, connect with timeout, peer address, read/write timeouts, bounded read, write-all, flush and shutdown.
- `hertz_runtime::http::parse_request`: bounded HTTP/1.0 and HTTP/1.1 request-line/header parsing and Content-Length body framing.
- `hertz_runtime::http::serialize_response`: response serialization with computed Content-Length and CR/LF injection rejection for reason and content-type fields.
- Loopback transfer, bounded-read, parser-boundary and response-serialization test code is present; execution evidence must be recorded against the exact candidate commit.

## Deliberate limitations

- These are internal Rust APIs. No stable C ABI or generated-code ABI is exported, and Hertz source cannot import or call them.
- The HTTP parser rejects Transfer-Encoding, duplicate headers, trailing/pipelined bytes and unsupported versions. It is not a complete RFC 9112 implementation.
- No TLS, async executor, HTTP/2, WebSocket, multipart, streaming body, keep-alive/pipelining or DNS fallback policy is provided.
- No `std.net`, `std.http`, `std.json` or `std.url` Hertz source modules are linked into compiled programs.
- Linux loopback tests do not establish Windows support. Windows-hosted compile, link and runtime tests remain mandatory.

## Required next gates

1. Define and implement a versioned runtime ABI with explicit ownership, allocation/release and error contracts.
2. Connect generated Hertz code to the ABI and add import resolution plus standard-library linking.
3. Expose string/byte/result primitives and the network/HTTP operations to Hertz source.
4. Add JSON and URL/query modules with bounds and conformance tests.
5. Compile a `.hz` HTTP server, run a real loopback client against the produced executable, and run equivalent tests on Linux and Windows.
6. Only then prepare release artifacts, checksums, changelog and `v0.0.6` tag.

## Crest dependency

Crest must remain blocked from claiming executable framework behavior until the above source-level API exists. Crest implementation files must be `.hz` source; Rust belongs only in the Hertz compiler/runtime, not in the Crest framework.
