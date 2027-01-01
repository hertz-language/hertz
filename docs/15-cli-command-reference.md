# hz CLI Command Reference

**Executable:** hz
**Source extension:** .hz
**Version:** 0.0.6-dev
**Status:** Experimental compiler prototype; Spectrum package management is planned.

## Implemented commands

| Command | Responsibility | Status |
|---|---|---|
| hz | Print help when no arguments are supplied | Implemented |
| hz help, hz --help, hz -h | Print command help | Implemented |
| hz version, hz --version, hz -V | Print CLI version | Implemented |
| hz status | Show compiler and runtime implementation status | Implemented |
| hz doctor | Check native linker and platform prerequisites | Implemented |
| hz self-update | Download, checksum-verify and atomically install the latest stable CLI release | Implemented |
| hz self-update --check | Check the latest stable CLI version without installing | Implemented |
| hz self-update --version VERSION | Install a specific tagged CLI release | Implemented |
| hz parse file.hz | Parse source with the current Python-style syntax frontend | Implemented |
| hz check file.hz | Run static checks for the supported semantic subset | Implemented |
| hz object file.hz | Emit a Cranelift native object file | Implemented |
| hz link file.o | Link a Hertz object file into a native executable | Implemented |
| hz compile file.hz | Compile and link a native executable | Implemented |
| hz run file.hz | Compile, link and execute a native program | Implemented |

The executable is named hz on Linux/macOS and hz.exe on Windows. The language product remains Hertz; the terminal executable name is not hertz.

## Planned Spectrum and project commands

These are the package workflow requested for Hertz. They are reserved command names in the current CLI but do not execute package operations yet.

| Command | Responsibility | Status |
|---|---|---|
| hz init | Initialize a Hertz project | Planned |
| hz search | Search Spectrum, the planned Hertz package registry/catalog | Planned |
| hz info | Show package information and metadata | Planned |
| hz add | Add a dependency to the project manifest | Planned |
| hz remove | Remove a dependency from the project manifest | Planned |
| hz install | Resolve and install project dependencies | Planned |
| hz list | List installed project packages/dependencies | Planned |
| hz update | Update dependencies and lockfile resolutions | Planned |
| hz build | Build the project distribution/package | Planned |
| hz publish | Publish a validated package to Spectrum | Planned |

### Meaning of hz build

hz build is the project build-and-distribution entry point. For an executable project, it must invoke the compiler pipeline and include the native executable in the distributable artifact. The existing hz compile command is the direct source-to-native-executable operation.

### Spectrum prerequisites

Before implementing registry commands, define:

- Canonical package identity and namespace ownership.
- Registry API, discovery/search contract and metadata schema.
- Semantic versioning and dependency version constraints.
- Deterministic resolver and lockfile format.
- Package archive format, checksums and integrity verification.
- Authentication, token storage, publish permissions and ownership transfer.
- Yank/deprecate/unpublish policy and immutable release rules.
- Offline cache and reproducible installation behavior.

## Other planned developer commands

| Command | Responsibility | Status |
|---|---|---|
| hz test | Discover and run Hertz tests | Planned |
| hz fmt | Format Hertz source | Planned |
| hz lint | Run static lint diagnostics | Planned |
| hz doc | Generate API documentation | Planned |
| hz repl | Start an interactive Hertz session | Planned |
| hz lsp | Start the language server over stdio | Planned |

## Exit-code contract

| Exit code | Meaning |
|---:|---|
| 0 | Implemented command completed successfully |
| 1 | Implemented command failed |
| 2 | Unknown command or invalid command invocation |
| 3 | Known planned command is not implemented yet |

A planned command returns an explicit not-implemented diagnostic and exit code 3. It must never silently succeed or pretend to perform its responsibility.

## Language and runtime invariants

1. Hertz source uses Python-style syntax for the selected language profile; CLI naming does not authorize custom source syntax.
2. Parser acceptance is not semantic or runtime support.
3. No CPython interpreter/runtime fallback is permitted.
4. No C source generation or C compiler fallback is permitted.
5. A command must share compiler diagnostics and must not bypass type checking or MIR verification gates.

## Diagnostic output

The parse and check commands accept --format text (default) or --format json.

~~~sh
hz parse main.hz --format text
hz parse main.hz --format json
hz check main.hz --format=json
~~~

Text output includes a source excerpt and caret when a diagnostic has a source span. Tabs are expanded to four-column tab stops; source columns are one-based Unicode-scalar columns and byte ranges remain UTF-8 offsets.

JSON output is a JSON array of diagnostic objects. Each object contains code, severity, message, source, span, labels, notes and suggestions. The span is null when a compiler stage has not yet attached source mapping. JSON is written to stderr on failure so stdout remains available for successful command output.


## `hz graph`

`hz graph <entry.hz> [--search-root DIR]` resolves the source import graph, reports unresolved imports and cycles, and prints deterministic dependency-first initialization order. Repeat `--search-root` to add search roots. This command does not type-check imported symbols or compile/link multiple modules.


## `hz classes`

`hz classes <file.hz>` validates the initial typed class declaration profile and prints the discovered fields and instance-method signatures. `hz check` runs the same declaration validation alongside the existing top-level function checker. Neither command implies native class construction, field access, method dispatch or object lifetime support.
