# Runtime and native-code security policy

**Status:** Design policy for future runtime and extension work. Hertz is not a sandbox and the current compiler is experimental.

## Resource limits and failure behavior

The current compiler has no general-purpose Hertz runtime, scheduler, heap allocator or package execution service. It therefore does not claim runtime resource isolation.

Any future runtime or tool that executes Hertz code must define configurable limits for:
- compilation wall time and memory;
- generated artifact size;
- runtime wall time and instruction/fuel budget where enforceable;
- heap and stack memory;
- thread/task count and open handles;
- filesystem and network access;
- recursion and nested input depth.

Limit exhaustion must produce a documented, deterministic error where possible. The runtime must not silently continue after memory corruption or an unrecoverable invariant failure. Limits are defense-in-depth, not a substitute for process isolation when running untrusted code.

## Safe deserialization

No general-purpose Hertz object deserialization API is currently supported. Future deserializers must:
- prefer data-only formats with explicit schemas;
- never execute constructors, imports, callbacks or arbitrary code while decoding untrusted input;
- enforce maximum input size, nesting depth, collection length and allocation budget;
- reject duplicate or ambiguous fields where they affect security-sensitive meaning;
- validate version and schema before constructing runtime values;
- document canonicalization, encoding and error behavior;
- include malformed, adversarial and resource-exhaustion tests.

Executable object formats and implicit pickle-like behavior are not safe defaults. Any compatibility implementation for such a format requires a separate threat model and explicit opt-in.

## Native extension trust boundary

Native extensions execute with the process privileges of the host application. They are trusted native code, not sandboxed plugins. Loading an extension can compromise memory safety, process integrity, confidentiality and availability.

Before an extension ABI or loader is released, it must define ABI negotiation, symbol allowlisting, ownership and allocator rules, callback/threading rules, error translation, version compatibility and crash-isolation limitations. Never unwind across a C ABI boundary. Never free memory with an allocator different from the allocator that created it.

CPython extension modules and the CPython C API are not compatible with the Hertz native extension ABI. Hertz does not embed CPython to load them.

## Security reporting

Report vulnerabilities using GitHub's private vulnerability reporting feature. Do not place exploit details, credentials or personal data in public issues. Include affected version/commit, platform, reproduction steps and impact. Maintainers coordinate severity, remediation and disclosure; no response-time SLA is promised for this experimental project. See the repository `SECURITY.md` for the current reporting route.

## Current limitations

- Hertz is not a hardened sandbox.
- There is no production runtime resource limiter.
- There is no stable extension ABI or extension loader.
- Package signatures, sandboxing and a full runtime security audit remain future work.
- Do not run untrusted Hertz programs or native extensions on sensitive systems.
