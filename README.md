# Hertz

**Python syntax. Native compilation. No CPython runtime.**

Hertz is an experimental statically checked, native-compilation language project. Hertz source uses a Rust parser configured for Python 3.14 grammar and `.hz` files. The v0.0.2 release used a Python AST frontend and C bootstrap backend. The v0.0.3 development branch is migrating parsing, semantic checking, native code generation and linking to Rust.

> **Development status: v0.0.3 published.** Download the [Hertz v0.0.3 release](https://github.com/hertz-language/hertz/releases/tag/v0.0.3) for Linux x86_64 and Windows x86_64. The published v0.0.2 release remains the older Python/C bootstrap. The v0.0.3 branch has a Rust-native parser, restricted static checker, Cranelift backend, and Linux/Windows x86_64 linker implementations. Release publication is gated on the final hosted Linux and Windows build, link, run, and packaged-archive tests. Hertz is not a complete Python-compatible implementation.

## Install a prebuilt CLI

Download the matching archive from the [GitHub Releases](https://github.com/hertz-language/hertz/releases) page:

- Linux x86_64: `hertz-linux-x86_64.tar.gz`
- Windows x86_64: `hertz-windows-x86_64.zip`

The published v0.0.2 archive is the historical bootstrap and requires Python 3.14 plus a C compiler. The v0.0.3 release candidate is a separate Rust-native compiler and does not use that frontend. See [the installation guide](docs/INSTALL.md) for v0.0.3 platform prerequisites and commands.

**v0.0.3 development prerequisites:** Parsing, checking and Cranelift object generation do not require Python or a C compiler. Linux x86_64 executable linking currently requires GNU `ld` and glibc development startup objects (`binutils` and `libc6-dev` on Ubuntu). Windows x86_64 executable linking uses the MSVC linker and Windows SDK import library (`link.exe` and `kernel32.lib`); install Visual Studio Build Tools with the Windows SDK. Hertz does not generate or compile C source.

## Build from source

```bash
cargo build --release
./target/release/hertz parse examples/hello.hz
./target/release/hertz check examples/hello.hz
./target/release/hertz compile examples/hello.hz
./target/release/hertz run examples/hello.hz
```

## Python syntax

```python
def add(left: int, right: int) -> int:
    return left + right


def main() -> int:
    answer: int = add(19, 23)
    return answer
```

The v0.0.3 release candidate uses a Rust-native parser adapter configured for Python 3.14 grammar, a strict typed semantic frontend, Cranelift object generation, and platform-native Linux/Windows x86_64 linkers. The executable subset currently supports annotated `int`/`bool` functions, locals, assignments, direct calls, addition/subtraction/multiplication, comparisons, `if`/`else`, `while` and returns. I/O, division/modulo, strings, collections, imports and many other constructs are not yet lowered. Unsupported constructs receive diagnostics; there is no Python/C fallback.

## Commands

- `hertz parse file.hz` parses using the Rust-native parser configured for Python 3.14 grammar; parser acceptance does not claim executable support.
- `hertz check file.hz` parses and checks the currently supported Hertz static semantics.
- `hertz object file.hz` emits a Cranelift native object (`.o` on Linux, `.obj` on Windows) for the restricted typed integer/bool subset. It does not link an executable.
- `hertz compile file.hz` emits `file.hertz-bin` on Linux or `file.hertz-bin.exe` on Windows through the Rust-native Cranelift and platform linker path.
- `hertz run file.hz` compiles and executes that native artifact; the Hertz process returns the program's exit code. The sample returns `42`, so check it with `echo $?` in a shell.
- Windows native executable linking uses the MSVC linker and Windows SDK; release publication requires the hosted Windows CI smoke test to pass.
- `hertz doctor` verifies the host linker, CRT and platform SDK prerequisites.
- `hertz status` shows the compiler/runtime boundary.

## Compatibility boundaries

- Python grammar parsing is not Python semantic compatibility.
- Imports and package resolution are not implemented in this release.
- Lists, dictionaries, classes, generators, comprehensions, exceptions, decorators, async, reflection, dynamic imports, and CPython extension loading are not yet supported for native execution.
- `int` currently uses signed 64-bit two's-complement wrapping arithmetic, not Python's arbitrary-precision integer semantics. See `docs/18-v0.0.3-subset-semantics.md` for exact executable-subset rules.
- `hertz parse`, `check`, `object`, `compile` and `run` use Rust-native frontend and backend stages on Linux x86_64 and Windows x86_64. The supported executable subset is intentionally narrow; unsupported syntax receives diagnostics rather than falling back to Python or C.
- Linux executable linking uses GNU `ld` and glibc startup objects; Windows uses `link.exe` and `kernel32.lib`. Neither path generates C source or invokes a C compiler for Hertz programs.
- Generated executables do not embed, link, bundle, or invoke CPython.

## Runtime independence check

Generated Linux executables are native system binaries linked against the host glibc. The Rust-native compiler path does not invoke or link CPython. The release workflow verifies checksums, extracts both platform archives, runs `hertz doctor`, and compiles/executes the sample before publishing. Release status is tracked in `task.md`.

See `docs/19-v0.0.3-release-scope.md`, `docs/compatibility-matrix.json`, `docs/INSTALL.md`, and `docs/18-v0.0.3-subset-semantics.md` for the exact v0.0.3 contract, capabilities, install prerequisites, and limitations. See the remaining `docs/` for longer-term language direction and architecture. The long-term objective is an independent Hertz parser/runtime followed by HME and self-hosting.


## Project policies

- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Language compatibility and evolution](docs/22-language-compatibility-and-evolution.md)
- [RFC process](docs/rfcs/README.md)
