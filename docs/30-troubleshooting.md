# Troubleshooting

## `hz: command not found`

Build from the development source with `cargo build --workspace --release`, then run `./target/release/hz` (Linux/macOS) or `target\\release\\hz.exe` (Windows). The published v0.0.3 artifact uses the older `hertz` executable name.

## `cannot start GNU ld`

Install GNU binutils and ensure `ld` is on PATH. Set `HERTZ_LD` to an explicit linker executable if needed.

## Missing glibc startup objects

On Ubuntu/Debian install:

```sh
sudo apt install binutils libc6-dev
```

The linker needs `Scrt1.o`, `crti.o`, `crtn.o` and `libc.so` in a supported system library directory.

## MSVC linker or kernel32.lib not found

Use a Visual Studio Developer PowerShell with the MSVC toolchain and Windows 10/11 SDK installed. Verify `link.exe` is on PATH and the SDK contains `um\\x64\\kernel32.lib`. Set `HERTZ_LINKER` or `HERTZ_KERNEL32_LIB` only when selecting an explicit valid path.

## Parser accepts a construct but compilation rejects it

Parsing checks grammar only. The current compiler implements a restricted, statically typed subset. Consult the compatibility matrix; unsupported constructs must be rejected rather than executed by Python.

## Type mismatch

Hertz requires explicit supported scalar types and does not silently coerce arbitrary Python values. Check annotations and assignments. Current diagnostics may point to a containing function rather than the exact expression for some typed semantic errors.

## Spectrum command reports not implemented

Commands such as `hz init`, `hz search`, `hz add` and `hz publish` are reserved/planned. They do not currently provide package-manager functionality.

## Reporting a defect

Include the exact CLI command, Hertz source input, compiler version, OS/architecture, complete diagnostic and whether the issue reproduces on the current development branch. Do not publish secrets or vulnerability exploit details; use the private security reporting process for security issues.
