# Hertz

**Python syntax. Native compilation. No CPython runtime.**

Hertz is an experimental statically checked, native-compilation language project. Hertz source uses Python 3.14 grammar and `.hz` files. The v0.0.2 release used a Python AST frontend and C bootstrap backend. The v0.0.3 development branch is migrating parsing, semantic checking, native code generation and linking to Rust.

> **Development status: v0.0.3 migration in progress.** The published v0.0.2 release remains the older Python/C bootstrap. The current development branch has a Rust-native parser, limited static checker, Cranelift object backend and Linux x86_64 linker. It is not yet a complete Python-compatible implementation or a ready v0.0.3 release.

## Install a prebuilt CLI

Download the matching archive from the [GitHub Releases](https://github.com/hertz-language/hertz/releases) page:

- Linux x86_64: `hertz-linux-x86_64.tar.gz`
- Windows x86_64: `hertz-windows-x86_64.zip`

For the currently published v0.0.2 archive, keep `hertz` (or `hertz.exe`) beside `python_frontend.py`; that historical release requires Python 3.14 and a C compiler for source compilation. The v0.0.3 development branch removes that frontend and is not published yet.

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

The current development branch uses a Rust-native parser adapter configured for Python 3.14 grammar, a strict typed semantic frontend, Cranelift object generation and a Linux x86_64 GNU ld linker. The executable subset currently supports annotated `int`/`bool` functions, locals, assignments, direct calls, addition/subtraction/multiplication, comparisons, `if`/`else`, `while` and returns. I/O, division/modulo, strings, collections, imports and many other constructs are not yet lowered. Unsupported constructs receive diagnostics; there is no Python/C fallback.

## Commands

- `hertz parse file.hz` parses the selected Python 3.14 grammar without claiming executable support.
- `hertz check file.hz` parses and checks the currently supported Hertz static semantics.
- `hertz object file.hz` emits a Cranelift native object (`.o` on Linux, `.obj` on Windows) for the restricted typed integer/bool subset. It does not link an executable.
- `hertz compile file.hz` emits `file.hertz-bin` through the Rust-native Cranelift + GNU ld path on Linux x86_64.
- `hertz run file.hz` compiles and executes that native artifact; the Hertz process returns the program's exit code. The sample returns `42`, so check it with `echo $?` in a shell.
- Windows native executable linking uses the MSVC linker and Windows SDK; the hosted Windows CI/release matrix is configured to verify this path.
- `hertz doctor` verifies the host linker, CRT and platform SDK prerequisites.
- `hertz status` shows the compiler/runtime boundary.

## Compatibility boundaries

- Python grammar parsing is not Python semantic compatibility.
- Imports and package resolution are not implemented in this release.
- Lists, dictionaries, classes, generators, comprehensions, exceptions, decorators, async, reflection, dynamic imports, and CPython extension loading are not yet supported for native execution.
- `int` currently uses signed 64-bit two's-complement wrapping arithmetic, not Python's arbitrary-precision integer semantics. See `docs/18-v0.0.3-subset-semantics.md` for exact executable-subset rules.
- `hertz parse`, `check`, `object`, `compile` and `run` use Rust-native frontend and backend stages on Linux x86_64. The supported executable subset is intentionally narrow; unsupported syntax receives diagnostics rather than falling back to Python or C.
- Linux executable linking uses GNU `ld` and glibc startup objects; Windows uses `link.exe` and `kernel32.lib`. Neither path generates C source or invokes a C compiler for Hertz programs.
- Generated executables do not embed, link, bundle, or invoke CPython.

## Runtime independence check

Generated Linux executables are native system binaries linked against the host glibc. The Rust-native compiler path does not invoke or link CPython. Clean-machine installation verification remains pending.

See `docs/` for the language direction, type system, compiler design, runtime design, migration model and conformance strategy. The long-term objective is an independent Hertz parser/runtime followed by HME and self-hosting.
