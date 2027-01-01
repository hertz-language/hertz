# Native extension author guide

**Status:** Planning guide only. Hertz has no stable native extension ABI, extension loader or SDK. Do not ship a binary that claims to target an official Hertz ABI.

## Compatibility boundary

Hertz extensions are intended for CPython-independent native libraries. CPython extension modules and the CPython C API are not compatible with Hertz and must not be loaded or linked as Hertz extensions.

## Requirements for a future extension

An accepted ABI must document:
- ABI version and capability negotiation;
- exported symbol names and calling convention;
- value representation and type validation;
- ownership transfer, lifetime, allocator pairing and destruction;
- error representation and translation;
- callback, reentrancy and thread-safety rules;
- platform/architecture compatibility and binary format;
- package integrity, provenance and trust requirements.

Do not allow language exceptions or Rust panics to unwind across a C ABI boundary. Do not free memory using a different allocator from the one that allocated it. Treat an in-process native extension as fully trusted code; it can access the host process and is not sandboxed.

## Current status

The design proposal is in `docs/12-native-extension-abi.md`. Until that proposal is replaced by an accepted, versioned ABI and a tested loader:
- there is no supported extension SDK;
- there is no stable header or import library;
- there is no binary compatibility promise;
- extension authors should not target internal compiler symbols or implementation details.

Contributions should begin with an RFC and ABI compatibility tests, not with an unofficial binding to internal Rust types.
