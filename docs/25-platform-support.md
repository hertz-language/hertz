# Platform support and host contracts

**Status:** Current v0.0.3/v0.0.4 implementation inventory. A platform is supported only for the stages explicitly listed below.

## Supported native targets

| Target | Parser/checker/object generation | Native linker | Native execution evidence | Status |
|---|---|---|---|---|
| Linux x86_64, GNU/glibc | Rust-native | GNU ld + glibc startup objects | Local compile/link/run test and CI release smoke-test definition | Supported development target |
| Windows x86_64, MSVC | Rust-native | MSVC link.exe + Windows SDK kernel32.lib | Windows release workflow contains compile/link/run gate; current branch requires hosted runner confirmation | Conditional development target |

No native compiler support is claimed for Linux ARM64, Windows ARM64, macOS (either architecture), or WebAssembly. Parser/checker availability on a host does not imply native code generation or linking on that host.

## System library and linker discovery

### Linux x86_64

- Linker executable: `HERTZ_LD`, otherwise `ld` from PATH.
- Required startup files: `Scrt1.o`, `crti.o`, `crtn.o`, and `libc.so`.
- Search directories currently include `/usr/lib/x86_64-linux-gnu`, `/usr/lib64`, and `/usr/lib`.
- Dynamic loader candidates include `/lib64/ld-linux-x86-64.so.2` and `/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2`.
- Ubuntu/Debian prerequisites: `binutils` and `libc6-dev`.

### Windows x86_64

- Linker executable: `HERTZ_LINKER`, otherwise `link.exe` from the configured developer environment.
- SDK import library: `HERTZ_KERNEL32_LIB` may select an explicit file; otherwise discovery uses `WindowsSdkDir` or `ProgramFiles(x86)\Windows Kits\10`, `WindowsSDKVersion` when available, and the SDK version directories.
- Required import library: `um\x64\kernel32.lib`.
- Install Visual Studio Build Tools with the MSVC toolchain and Windows 10/11 SDK.

The compiler reports missing tools and files explicitly. It must not silently substitute a different linker or C compiler.

## Portability contracts

The current executable subset exposes no general filesystem, process-spawning, or networking standard-library API. Therefore there is no cross-platform API compatibility promise for those facilities yet.

When such APIs are introduced, they must:
- use explicit Hertz-owned contracts rather than leaking host-specific path or handle assumptions;
- document path encoding, normalization, permissions, symlink behavior and error mapping;
- document process argument handling, environment inheritance, exit status and handle lifetime;
- document network address, timeout, TLS verification, cancellation and error behavior;
- have platform-specific tests and a shared behavioral conformance suite.

## Release policy

A target may be advertised as supported only after its exact release commit passes the native build, link, execution, artifact extraction and dependency-inspection gates. Cross-compilation or successful Rust compilation alone is insufficient. Keep unverified targets listed as unsupported or conditional.
