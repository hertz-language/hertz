# Hertz

**Python syntax. Native execution. Independent runtime.**

Hertz is an experimental statically checked, native-compilation language project. Hertz source uses Python 3.14 grammar and `.hz` files. The v0.0.2 bootstrap compiler parses source with Python's standard-library AST frontend, checks a documented typed scalar subset, emits C, and invokes a system C compiler to produce a standalone native executable.

> **Status: experimental v0.0.2.** Python grammar parsing is broad; executable semantic support is limited. This release is not a drop-in Python implementation, does not execute arbitrary Python programs, and does not yet contain a self-hosted parser, LLVM/Cranelift backend, or general-purpose Hertz runtime.

## Install a prebuilt CLI

Download the matching archive from the [GitHub Releases](https://github.com/hertz-language/hertz/releases) page:

- Linux x86_64: `hertz-linux-x86_64.tar.gz`
- Windows x86_64: `hertz-windows-x86_64.zip`

Extract the archive and keep `hertz` (or `hertz.exe`) beside `python_frontend.py`. Add that directory to your `PATH` to invoke `hertz` from any project. The CLI does not require Rust to be installed.

**Compiler prerequisites:** Python 3.14 and a C11 compiler are still required to parse/check/compile Hertz source. Install GCC/Clang on Linux (`build-essential` on Ubuntu); on Windows install MinGW-w64 GCC and ensure `gcc` is on `PATH`. You can override the Python executable with `HERTZ_PYTHON` and the C compiler with `CC`.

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


def main() -> None:
    answer: int = add(19, 23)
    print(str(answer))
```

On the v0.0.3 development branch, `hertz parse` uses a Rust-native parser adapter configured for Python 3.14 grammar. `hertz check` now uses a Rust semantic frontend for a deliberately limited typed subset. `hertz compile` and `hertz run` still use the temporary Python frontend and C11 bootstrap backend; their removal is a release blocker. The current native subset supports annotated functions with scalar `int`, `float`, `bool`, `str`, and `None` types; local annotated assignments; assignments; returns; calls to defined functions; scalar arithmetic; comparisons; boolean expressions; `if`, `while`, `pass`, and a constrained `print`/conversion builtin set. Unsupported constructs receive diagnostics.

## Commands

- `hertz parse file.hz` parses the selected Python 3.14 grammar without claiming executable support.
- `hertz check file.hz` parses and checks the currently supported Hertz static semantics.
- `hertz object file.hz` emits a Cranelift native object (`.o` on Linux, `.obj` on Windows) for the restricted typed integer/bool subset. It does not link an executable.
- `hertz compile file.hz` emits `file.hertz-bin` through the legacy bootstrap backend.
- `hertz run file.hz` compiles and executes that native artifact.
- `hertz status` shows the compiler/runtime boundary.

## Compatibility boundaries

- Python grammar parsing is not Python semantic compatibility.
- Imports and package resolution are not implemented in this release.
- Lists, dictionaries, classes, generators, comprehensions, exceptions, decorators, async, reflection, dynamic imports, and CPython extension loading are not yet supported for native execution.
- `int` currently uses a signed 64-bit native representation, not Python's arbitrary-precision integer semantics.
- `hertz check` uses the Rust parser and typed semantic frontend for its supported subset. `hertz compile` and `hertz run` still require the temporary Python 3.14 frontend on this development branch. Generated executables do not embed, link, bundle, or invoke CPython.
- `hertz object` now runs the Rust parser, source-to-HIR lowering, strict type checker and Cranelift object emitter without Python or a C compiler for a narrow integer/bool function subset. It does not link or run the object; `hertz compile` and `hertz run` still use the bootstrap C11 code generator.

## Runtime independence check

Generated executables are native system binaries. CI executes a native smoke test and checks linked libraries for CPython dependencies. This does not imply the compiler frontend itself is Python-free.

See `docs/` for the language direction, type system, compiler design, runtime design, migration model and conformance strategy. The long-term objective is an independent Hertz parser/runtime followed by HME and self-hosting.
