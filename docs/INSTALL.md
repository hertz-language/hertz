# Installing the Hertz development CLI

The v0.0.4 release executable is named `hz` (`hz.exe` on Windows). The historical v0.0.3 release used the older `hertz` executable name.

## Build from source

Install rustup, then clone the compiler repository. The repository pins Rust 1.100.1 in `rust-toolchain.toml`; rustup selects this toolchain automatically and installs the requested `rustfmt` and `clippy` components. The workspace declares Rust 1.98 as its minimum supported version, while CI and development verification use the pinned 1.100.1 toolchain:

~~~bash
git clone https://github.com/hertz-language/hertz.git
cd hertz
cargo build --workspace --release
~~~

The compiler executable is target/release/hz on Linux/macOS and target/release/hz.exe on Windows.

## Linux x86_64

Install the native linker and glibc startup objects:

~~~bash
sudo apt update
sudo apt install -y binutils libc6-dev
~~~

Verify the selected toolchain and compiler prerequisites:

~~~bash
rustc --version
cargo --version
rustfmt --version
clippy-driver --version
~~~

Expected Rust compiler version: `rustc 1.100.1`.


~~~bash
./target/release/hz version
./target/release/hz doctor
~~~

The Linux linker path uses GNU ld and glibc development startup objects. The compiler does not require Python, GCC or Clang for Hertz compilation.

## Windows x86_64

Install Visual Studio Build Tools with the C++ build tools and Windows 10/11 SDK components. The compiler invokes the MSVC linker and uses the SDK kernel32.lib; it does not invoke cl.exe to compile Hertz source.

Build from a Developer PowerShell:

~~~powershell
cargo build --workspace --release
.\target\release\hz.exe version
.\target\release\hz.exe doctor
~~~

## Parse, check, compile and run

Create main.hz:

~~~python
def add(left: int, right: int) -> int:
    return left + right


def main() -> int:
    answer: int = add(19, 23)
    return answer
~~~

Run:

~~~bash
hz parse main.hz
hz check main.hz
hz compile main.hz
hz run main.hz
~~~

The example returns process exit code 42. The current compiler supports only a restricted statically checked subset; consult the compatibility matrix and subset semantics before relying on a construct.

## Spectrum package commands

The package commands hz init/search/info/add/remove/install/list/update/build/publish are planned and are not available in the current CLI. See docs/15-cli-command-reference.md for their intended responsibilities.
