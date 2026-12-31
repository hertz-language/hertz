# Hertz

**Python syntax. Native compilation. No CPython runtime.**

Hertz is an experimental, strictly statically typed native-compilation language with Python-style syntax. Hertz supports a deliberately selected Python syntax profile, not all Python syntax or runtime behavior. Source files use the .hz extension; the compiler and runtime are implemented in Rust.

> **Current development:** v0.0.6 is scoped as a practical foundational compiler release: selected typed Python-style syntax, scalar static typing, direct calls, control flow, native scalar/float compilation and the hz toolchain. Advanced ownership/borrowing, managed values, strings/bytes, collections, callable values, multi-module linking, executable classes and Hertz-native standard-library APIs are deferred to v0.0.7. This is not a release candidate.
>
> **Execution boundary:** internal Rust runtime primitives and MIR ownership checks do not imply native Hertz support. A feature is supported only after source lowering, native code generation, linking and executable acceptance tests are complete.

The v0.0.4 release CLI is named `hz`; the historical v0.0.3 release used the executable name `hertz`.

## Build from source

Install the pinned Rust 1.100.1 toolchain and Cargo (rustup reads `rust-toolchain.toml`). Rust 1.98 is the declared minimum compiler version; the pinned toolchain is the verified development environment. Native executable linking also requires the host linker prerequisites described in docs/INSTALL.md.

~~~bash
git clone https://github.com/hertz-language/hertz.git
cd hertz
cargo build --workspace --release
~~~

The release CLI is produced at target/release/hz on Linux/macOS and target/release/hz.exe on Windows.

## Current CLI

~~~bash
./target/release/hz --help
./target/release/hz --version
./target/release/hz status
~~~

Implemented source/compiler commands:

- hz parse file.hz — parse source using the current Python-style syntax frontend.
- hz check file.hz — run the currently supported static semantic checks.
- hz object file.hz — emit a Cranelift native object for the supported subset.
- hz link file.o — link a Hertz object into a native executable.
- hz compile file.hz — compile and link a native executable.
- hz run file.hz — compile, link and execute a native program.
- hz doctor — inspect host linker and SDK prerequisites.
- hz self-update — check and install the latest stable Hertz CLI release.
- hz self-update --check — check for a newer release without installing it.
- hz status — show implemented compiler stages and runtime limits.
- hz version / hz --version — print the CLI version.
- hz help / hz --help — print command help.

The executable subset remains deliberately narrow. Parser acceptance does not imply that a construct is type-checked or executable. Unsupported constructs must produce diagnostics; there is no Python, CPython or C-source fallback.

## Spectrum package workflow — planned

The intended package workflow is:

| Command | Responsibility | Status |
|---|---|---|
| hz init | Initialize a Hertz project | Planned |
| hz search | Search Spectrum | Planned |
| hz info | Show package information | Planned |
| hz add | Add a dependency | Planned |
| hz remove | Remove a dependency | Planned |
| hz install | Install dependencies | Planned |
| hz list | List installed packages | Planned |
| hz update | Update dependencies | Planned |
| hz build | Build a project distribution | Planned |
| hz publish | Publish a package to Spectrum | Planned |

These package commands are reserved in the CLI but do not perform the described operations yet. They return exit code 3. Unknown commands return exit code 2.

The meaning of hz build is project build-and-distribution: executable projects must compile through the compiler pipeline and include their native artifact in the distribution. The existing hz compile command is the direct native-executable command.

## Python syntax

~~~python
def add(left: int, right: int) -> int:
    return left + right


def main() -> int:
    answer: int = add(19, 23)
    return answer
~~~

Hertz uses Python-style syntax for its selected language profile, not all Python syntax. Do not introduce custom syntax such as fn, let, struct, trait, impl or brace-delimited blocks.

## Compatibility boundaries

- The public compiler parser and semantic lowering now use the Hertz-owned Rust lexer, AST and parser for the selected syntax profile; Ruff parser dependencies have been removed.
- Static semantics and executable lowering cover only the documented subset.
- Function parameters and return types require annotations; supported local scalar types may be inferred. Any is explicit and never inferred. The native backend rejects Any until a dynamic runtime ABI is implemented.
- The current native subset includes annotated scalar functions, int/bool/float locals, assignments, direct same-module calls, supported integer arithmetic and binary64 float operations/comparisons, if/else, while and returns.
- Python int is arbitrary precision; the current Hertz int is signed 64-bit two's-complement with wrapping arithmetic.
- Imports, collections, classes, exceptions, generators, comprehensions, async, I/O and a general-purpose standard library/runtime are not yet implemented for native execution.
- No CPython runtime is embedded, linked, bundled, invoked or used as a fallback.
- Typed semantic-IR-to-MIR lowering supports locals, scalar operations, direct calls, returns, if/else, while, short-circuit booleans and the documented float subset. Cranelift consumes MIR only after verifier success.

## Installers and self-update

Linux x86_64 (glibc- and musl-based distributions):

~~~bash
curl -fsSL https://raw.githubusercontent.com/hertz-language/hertz/main/scripts/install-hz.sh | sh
~~~

Windows x86_64, from PowerShell:

~~~powershell
irm https://raw.githubusercontent.com/hertz-language/hertz/main/scripts/install-hz.ps1 | iex
~~~

The installers verify the SHA-256 sidecar before installing. The Linux installer uses a user-local install directory by default; set HERTZ_INSTALL_DIR to override it. The Windows installer uses the current user's LocalAppData directory and updates the user PATH. The v0.0.6 release workflow is configured to publish Linux x86_64 glibc, Linux x86_64 musl and Windows x86_64 artifacts; publication is pending hosted CI and release gates. Native deb/rpm/AppImage/MSI packages, ARM64 and other CPU architectures are not yet provided.

Use hz self-update --check to check for a stable release, or hz self-update to download, verify and install it. On Windows the replacement is applied after the current hz process exits. Self-update currently requires curl and the platform checksum tools.

## Project policies

- Contributing: CONTRIBUTING.md
- Code of Conduct: CODE_OF_CONDUCT.md
- Security policy: SECURITY.md
- Language compatibility and evolution: docs/22-language-compatibility-and-evolution.md
- Architecture Decision Records: docs/decisions/README.md
- RFC process: docs/rfcs/README.md
- CLI command reference: docs/15-cli-command-reference.md
- Getting started: docs/29-getting-started.md
- Platform support and installation: docs/25-platform-support.md and docs/INSTALL.md
- Python source and migration policy: docs/27-python-input-and-migration-policy.md
- Troubleshooting: docs/30-troubleshooting.md
- Contributor conformance tests: docs/28-contributor-conformance-tests.md
- Runtime/native-code security policy: docs/26-runtime-security-policy.md
- Branch policy: docs/31-branch-policy.md
- Package manifest/versioning proposal: docs/32-package-manifest-and-versioning.md
- Module resolution policy: docs/35-module-resolution-policy.md
- Runtime networking implementation status: docs/40-runtime-networking-implementation.md
- Benchmark methodology: docs/33-benchmark-methodology.md
- Self-hosting exit criteria: docs/34-self-hosting-exit-criteria.md
- Optimization correctness policy: docs/36-optimization-policy.md
- Native extension author guide (proposal only): docs/37-native-extension-author-guide.md
- Package publishing guide (planned workflow): docs/38-package-publishing-guide.md

## Contributing

Start with [CONTRIBUTING.md](CONTRIBUTING.md) and the detailed [Contributor Guide](docs/CONTRIBUTOR_GUIDE.md). The intended GitHub label taxonomy is documented in [CONTRIBUTION_LABELS.md](docs/CONTRIBUTION_LABELS.md).

Community process: [Community Operations](docs/COMMUNITY_OPERATIONS.md). GitHub Discussions and Projects V2 availability must be verified by organization maintainers.
