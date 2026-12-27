# Installing Hertz v0.0.3

Hertz v0.0.3 is an experimental native compiler prototype. Download the archive matching the host architecture from the GitHub Releases page. The compiler archive does not bundle a compiler toolchain or a general-purpose Hertz runtime.

## Linux x86_64 (Ubuntu)

Install the native linker and glibc startup objects:

```bash
sudo apt update
sudo apt install -y binutils libc6-dev
```

Download `hertz-linux-x86_64.tar.gz`, then:

```bash
mkdir -p "$HOME/.local/opt/hertz"
tar -xzf hertz-linux-x86_64.tar.gz -C "$HOME/.local/opt/hertz"
chmod +x "$HOME/.local/opt/hertz/hertz"
mkdir -p "$HOME/.local/bin"
ln -sf "$HOME/.local/opt/hertz/hertz" "$HOME/.local/bin/hertz"
```

Ensure `$HOME/.local/bin` is on `PATH`, then verify:

```bash
hertz version
hertz doctor
hertz parse examples/hello.hz
hertz check examples/hello.hz
hertz compile examples/hello.hz
hertz run examples/hello.hz
```

`hertz doctor` checks the GNU linker, glibc startup objects and dynamic loader. Hertz does not require Python, Rust, GCC or Clang for this compilation path.

## Windows x86_64

Install Visual Studio Build Tools with the C++ build tools and Windows 10/11 SDK components. Hertz invokes the MSVC linker and uses the SDK's `kernel32.lib`; it does not invoke `cl.exe` to compile Hertz source.

1. Download and extract `hertz-windows-x86_64.zip`.
2. Put the extracted `hertz.exe` directory on `PATH`.
3. Open a Developer PowerShell or a shell where the MSVC linker and Windows SDK are available.
4. Run:

```powershell
hertz version
hertz doctor
hertz parse examples/hello.hz
hertz check examples/hello.hz
hertz compile examples/hello.hz
hertz run examples/hello.hz
```

## Current language boundary

The compiler only executes the subset documented in `18-v0.0.3-subset-semantics.md` and `compatibility-matrix.json`. Python grammar parsing does not mean Python programs or packages run unchanged. Imports, I/O, strings, collections, classes, exceptions, async, and a standard library are not part of this release.
