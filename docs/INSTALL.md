# Installing the Hertz development CLI

The v0.0.5 development CLI executable is named `hz` (`hz.exe` on Windows). The historical v0.0.3 release used the older `hertz` executable name.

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

## Install from a published release

Linux x86_64 on glibc- and musl-based distributions:

~~~bash
curl -fsSL https://raw.githubusercontent.com/hertz-language/hertz/main/scripts/install-hz.sh | sh
~~~

Override the user-local installation directory with HERTZ_INSTALL_DIR. The script downloads the Linux x86_64 release archive and its SHA-256 sidecar, verifies the digest, extracts hz and installs it into the selected directory. It does not install GNU ld or libc development files. The current native linker targets glibc-based Linux; native linking on a musl host is not yet supported.

Windows x86_64 from PowerShell:

~~~powershell
irm https://raw.githubusercontent.com/hertz-language/hertz/main/scripts/install-hz.ps1 | iex
~~~

The PowerShell installer verifies the SHA-256 sidecar, installs hz.exe under the current user's LocalAppData Programs directory and adds that directory to the user PATH. Open a new terminal after installation.

## Update the CLI

~~~bash
hz self-update --check
hz self-update
hz self-update --version 0.0.5
~~~

The updater checks GitHub's latest stable release by default, selects the current OS/architecture artifact, verifies its SHA-256 sidecar and smoke-tests the downloaded binary before replacement. Linux replacement uses a same-directory rename and rollback backup. Windows stages a PowerShell helper that applies the replacement after the running hz process exits.

The v0.0.5 release workflow is configured to publish Linux x86_64 glibc, Linux x86_64 musl and Windows x86_64 CLI artifacts; those artifacts are not available until the release workflow succeeds. Native linking on a musl host, every CPU architecture and native distro package formats are not yet supported. SHA-256 verifies artifact integrity against the published sidecar; release signing is a separate future hardening task.
