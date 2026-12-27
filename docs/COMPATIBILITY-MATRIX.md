# Hertz v0.0.3 language capability matrix

This matrix distinguishes syntax acceptance from static semantics, lowering, runtime behavior and package compatibility. A feature is supported for execution only when every required column is verified.

## Compiler capability status (development branch)

| Feature | Rust parser | Rust type checker | Cranelift lowering | Runtime/linker | Status |
|---|---|---|---|---|---|
| Python 3.14 module grammar | Rust adapter backed by Ruff parser; representative fixture coverage | N/A | N/A | N/A | Partial; conformance corpus pending |
| `int` / `bool` types | Parsed | Custom HIR checker | Function arguments, integer/bool literals, arithmetic add/subtract/multiply, comparisons, local variables, direct calls, if/else and while; division and modulo explicitly rejected | No Hertz runtime; object only | Partial prototype |
| `float` | Parsed | Type algebra only | Not yet | Not yet | Not executable |
| `str` / `bytes` | Parsed | Type algebra only | Not yet | Not yet | Not executable |
| Typed functions | Parsed | HIR checker | Scalar function signatures | Object generation only | Partial prototype |
| Function calls | Parsed | HIR checker | Direct calls in expressions | Object generation only | Partial prototype |
| Local variables / assignment | Parsed | HIR checker | Not yet | Not yet | Not executable |
| Branches / loops | Parsed | Basic branch/loop HIR checks | Not yet | Not yet | Not executable |
| Collections / classes / generics | Parsed | Type algebra foundations only | Not yet | Not yet | Not executable |
| Exceptions / async / generators | Parsed where grammar supports them | Not implemented | Not implemented | Not implemented | Not executable |
| Imports / module graph | Parsed | Not implemented | Not implemented | Not implemented | Not executable |
| Standard library | Parsed | Not implemented | Not implemented | Not implemented | Not implemented |
| Package manager | N/A | N/A | N/A | Not implemented | Not implemented |
| LSP / formatter / test runner | N/A | N/A | N/A | Not implemented | Not implemented |

## Toolchain independence status

| Stage | Python required? | C compiler required? | Evidence |
|---|---:|---:|---|
| `hertz parse` | No | No | Integration test runs parser with empty PATH |
| `hertz check` | No | No | Rust parser + limited typed semantic IR; tested with empty PATH |
| `hertz object` | No | No | Rust parser + semantic IR + Cranelift object emission; tested with empty PATH and no `CC` |
| `hertz compile` | No | No C compiler; Linux requires GNU ld + glibc development files; Windows requires MSVC link.exe + Windows SDK | Rust parser + semantic IR + Cranelift object + platform linker; Linux locally verified, Windows hosted CI pending |
| `hertz run` | No | No C compiler; Linux requires GNU ld + glibc development files; Windows requires MSVC link.exe + Windows SDK | Rust-native compile + execute; Linux locally verified, Windows hosted CI pending |
| Cranelift object prototype / `hertz object` | No | No for object emission | Source-to-object end-to-end unit and CLI tests |
| Full v0.0.3 compiler distribution | Must be no | Must be no | Not yet verified; Windows hosted link/run and clean-machine installation pending |

See `docs/18-v0.0.3-subset-semantics.md` for the current integer, boolean, float, string, evaluation-order and entrypoint contract.

## Python ecosystem package matrix

No third-party Python package is considered compatible or executable through Hertz merely because its syntax parses. Package support requires exact package versions, platform evidence, import and API tests, runtime/ABI analysis and a recorded result.

| Category | Package | Version tested | Platform | Install | Import | Integration | Native extension | Notes |
|---|---|---|---|---|---|---|---|---|
| Scientific | NumPy | — | — | Not tested | Not tested | Not tested | — | |
| Scientific | SciPy | — | — | Not tested | Not tested | Not tested | — | |
| Data | Pandas | — | — | Not tested | Not tested | Not tested | — | |
| Data | Polars | — | — | Not tested | Not tested | Not tested | — | |
| ML | PyTorch | — | — | Not tested | Not tested | Not tested | — | |
| ML | TensorFlow | — | — | Not tested | Not tested | Not tested | — | |
| ML | JAX | — | — | Not tested | Not tested | Not tested | — | |
| ML | Transformers | — | — | Not tested | Not tested | Not tested | — | |
| ML | scikit-learn | — | — | Not tested | Not tested | Not tested | — | |
| Backend | FastAPI | — | — | Not tested | Not tested | Not tested | — | |
| Backend | Django | — | — | Not tested | Not tested | Not tested | — | |
| Backend | Flask | — | — | Not tested | Not tested | Not tested | — | |
| Backend | Pydantic | — | — | Not tested | Not tested | Not tested | — | |
| Backend | SQLAlchemy | — | — | Not tested | Not tested | Not tested | — | |
| HTTP | Requests | — | — | Not tested | Not tested | Not tested | — | |
| HTTP | HTTPX | — | — | Not tested | Not tested | Not tested | — | |
| Vision | OpenCV | — | — | Not tested | Not tested | Not tested | — | |
| Imaging | Pillow | — | — | Not tested | Not tested | Not tested | — | |
| Security | cryptography | — | — | Not tested | Not tested | Not tested | — | |
| XML | lxml | — | — | Not tested | Not tested | Not tested | — | |
| Cloud | Boto3 | — | — | Not tested | Not tested | Not tested | — | |
| Database | PyMongo | — | — | Not tested | Not tested | Not tested | — | |
| Testing | pytest | — | — | Not tested | Not tested | Not tested | — | |
| Packaging | pip | — | — | Not tested | Not tested | Not tested | — | |
